//! Pictures drawn without a window: egui frames rendered by egui's own wgpu renderer into a
//! texture, read back and saved as PNG. The graphics exports (`graphics.rs`) use it, at the STP
//! size with a transparent background; the snapshot test uses it for pictures of every screen.

use anyhow::{Context as _, Result};
use eframe::egui_wgpu::{self, wgpu};
use std::path::Path;
use std::sync::Mutex;

/// Run a future that wgpu resolves without an event loop (adapter and device requests).
fn block_on<F: std::future::Future>(f: F) -> F::Output {
    let mut f = std::pin::pin!(f);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
        std::thread::yield_now();
    }
}

/// A GPU renderer of egui frames into images.
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: egui_wgpu::Renderer,
}

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// The input for one frame `size` points big at `ppp` pixels a point.
pub fn input(size: egui::Vec2, ppp: f32) -> egui::RawInput {
    let mut input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), ..Default::default() };
    input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
    input
}

impl Renderer {
    /// `None` when there is no GPU to draw with.
    pub fn new() -> Option<Renderer> {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: wgpu::Backends::DX12 | wgpu::Backends::VULKAN, ..Default::default() });
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })).ok()?;
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()?;
        let renderer = egui_wgpu::Renderer::new(&device, FORMAT, egui_wgpu::RendererOptions::default());
        Some(Renderer { device, queue, renderer })
    }

    /// Run `frames` frames of `ui` on `ctx`, `size` points at `ppp` (layouts that measure
    /// themselves settle over a frame or two, pictures load on the first), and give the last one
    /// as an image. `transparent`: what egui leaves unpainted stays see-through, else black.
    pub fn render(&mut self, ctx: &egui::Context, size: egui::Vec2, ppp: f32, frames: usize, transparent: bool, mut ui: impl FnMut(&egui::Context)) -> image::RgbaImage {
        let px = [(size.x * ppp).round() as u32, (size.y * ppp).round() as u32];
        let mut out = None;
        for _ in 0..frames.max(1) {
            let o = ctx.run(input(size, ppp), &mut ui);
            for (id, delta) in &o.textures_delta.set {
                self.renderer.update_texture(&self.device, &self.queue, *id, delta);
            }
            for id in &o.textures_delta.free {
                self.renderer.free_texture(id);
            }
            out = Some(o);
        }
        let out = out.unwrap();
        let jobs = ctx.tessellate(out.shapes, out.pixels_per_point);
        let screen = egui_wgpu::ScreenDescriptor { size_in_pixels: px, pixels_per_point: out.pixels_per_point };
        let extent = wgpu::Extent3d { width: px[0], height: px[1], depth_or_array_layers: 1 };
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("export"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.renderer.update_buffers(&self.device, &self.queue, &mut encoder, &jobs, &screen);
        {
            let clear = if transparent { wgpu::Color::TRANSPARENT } else { wgpu::Color::BLACK };
            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("export"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(clear), store: wgpu::StoreOp::Store } })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                })
                .forget_lifetime();
            self.renderer.render(&mut pass, &jobs, &screen);
        }
        let row = (px[0] * 4).div_ceil(256) * 256;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * px[1]) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        encoder.copy_texture_to_buffer(texture.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, extent);
        self.queue.submit([encoder.finish()]);
        buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        let data = buffer.slice(..).get_mapped_range();
        let mut img = image::RgbaImage::new(px[0], px[1]);
        let w = (px[0] * 4) as usize;
        for y in 0..px[1] as usize {
            let start = y * row as usize;
            img.as_mut()[y * w..(y + 1) * w].copy_from_slice(&data[start..start + w]);
        }
        drop(data);
        buffer.unmap();
        // egui blends premultiplied colours: a PNG wants them straight.
        for p in img.pixels_mut() {
            if !transparent {
                p[3] = 255;
            } else if p[3] > 0 && p[3] < 255 {
                let a = p[3] as f32 / 255.0;
                for c in 0..3 {
                    p[c] = (p[c] as f32 / a).round().min(255.0) as u8;
                }
            }
        }
        img
    }
}

/// One renderer for the whole app, made the first time a picture is drawn.
static SHARED: Mutex<Option<Renderer>> = Mutex::new(None);

/// Draw `draw` on a transparent canvas `size` points big at `ppp`, with the app's look, and save
/// it as a PNG at `path`.
pub fn save_png(path: &Path, size: egui::Vec2, ppp: f32, mut draw: impl FnMut(&mut egui::Ui)) -> Result<()> {
    let mut shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    if shared.is_none() {
        *shared = Renderer::new();
    }
    let renderer = shared.as_mut().context("no graphics card to draw the picture with")?;
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    ctx.style_mut(|s| s.visuals.panel_fill = egui::Color32::TRANSPARENT);
    let img = renderer.render(&ctx, size, ppp, 3, true, |ctx| {
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| draw(ui));
    });
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).ok();
    }
    img.save(path).with_context(|| format!("could not write {}", path.display()))
}
