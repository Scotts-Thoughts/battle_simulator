// A small C interface to mGBA for the battle simulator. The core is created exactly the way
// Super Shuckie's mgba-rs creates it (mgba-rs/interface.cpp, mgba_rs_core_new): BIOS skipped, no
// BIOS image (mGBA's built-in one), the RTC on a fake epoch starting at 0, save states with save
// data and RTC. So a Super Shuckie Game Boy Advance `.save_state` loads here as it is, and a state
// made here plays back in Super Shuckie.
//
// On top of that: direct pointers to RAM and ROM (read every frame), switching the renderer off
// (mGBA's frameskip), which the simulator needs for speed and which changes nothing else, and
// hooks on code (see below).

#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>

#include <mgba/core/core.h>
#include <mgba/core/log.h>
#include <mgba/core/serialize.h>
#include <mgba-util/vfs.h>
#include <mgba/gba/core.h>
#include <mgba/internal/gba/gba.h>
#include <mgba/internal/gba/video.h>
#include <mgba/internal/arm/arm.h>

static void quiet_log(struct mLogger* logger, int category, enum mLogLevel level, const char* format, va_list args) {
	(void) logger;
	(void) category;
	(void) level;
	(void) format;
	(void) args;
}

static struct mLogger logger = { .log = quiet_log };

// Hooks: a Thumb instruction in ROM is replaced by `BKPT #HOOK_IMMEDIATE`. When the CPU reaches
// it, the hook does its work and the displaced instruction then executes through ARMRunFake, the
// way mGBA's own cheat engine runs its hooks: same registers, same pipeline, same cycle count
// (mGBA's BKPT costs no cycles), so a hooked run is the run it would have been.
#define HOOK_IMMEDIATE 0x5B
#define MAX_HOOKS 16

enum {
	// Copy EWRAM and IWRAM (and the registers) as they are when the instruction is reached.
	HOOK_RECORD = 0,
	// Overwrite the 32-bit variable at `arg` with the next value of the hook RNG (the ideal RNG
	// mode hooks the game's `Random` this way, so every call is independent of the last).
	HOOK_RESEED = 1,
	// The parity RNG mode (hooked at `Random+2`, the load of `gRngValue`, so an interrupt's own
	// `Random` cannot slip in between): when the caller (LR) lies in one of the parity ranges
	// (the battle logic), overwrite the 32-bit variable at `arg` with the next value of the hook
	// RNG; other callers (VBlank, animations) are left alone and only counted.
	HOOK_PARITY = 2,
};

// The modular inverse of the LCG multiplier 1103515245 (to pick a state that gives a value).
#define LCG_INV 0xEEB9EB65u

struct ParityCall {
	uint32_t lr;
	uint32_t value;
	uint32_t frame;
	uint32_t taken;
};

struct Hook {
	uint32_t address;
	uint16_t original;
	uint32_t kind;
	uint32_t arg;
};

struct Hit {
	uint32_t hook;
	uint32_t registers[17];
	uint8_t* ram;
};

#define HIT_RAM_SIZE (GBA_SIZE_EWRAM + GBA_SIZE_IWRAM)

struct SimGba {
	struct mCore* core;
	void* rom;
	size_t rom_size;
	uint32_t* pixels;
	int rendering;
	struct Hook hooks[MAX_HOOKS];
	size_t hook_count;
	struct Hit* hits;
	size_t hit_count;
	size_t hit_capacity;
	uint64_t hook_rng;
	// Parity mode: sorted, disjoint [start, end) ranges of the callers that take the stream.
	uint32_t* parity_ranges;
	size_t parity_range_count;
	// Boundary values a stream value is replaced with half the time (see run_hook).
	uint16_t* parity_edges;
	size_t parity_edge_count;
	int parity_log;
	struct ParityCall* parity_calls;
	size_t parity_call_count;
	size_t parity_call_capacity;
	uint64_t parity_noise;
	void (*default_bkpt16)(struct ARMCore* cpu, int immediate);
};

// The machine whose frame is running on this thread (hooks find their machine through it).
static _Thread_local struct SimGba* running;

enum {
	SIMGBA_OK = 0,
	SIMGBA_CREATE_FAILED = 1,
	SIMGBA_INIT_FAILED = 2,
	SIMGBA_BAD_ROM = 3,
};

#define SAVE_STATE_FLAGS (SAVESTATE_SAVEDATA | SAVESTATE_RTC)

static struct GBA* board(struct SimGba* g) {
	return (struct GBA*) g->core->board;
}

struct SimGba* simgba_new(const uint8_t* rom, size_t rom_size, uint32_t* error) {
	mLogSetDefaultLogger(&logger);
	struct SimGba* g = calloc(1, sizeof(*g));
	g->core = mCoreCreate(mPLATFORM_GBA);
	if (!g->core) {
		*error = SIMGBA_CREATE_FAILED;
		free(g);
		return NULL;
	}
	mCoreInitConfig(g->core, NULL);
	g->core->opts.skipBios = true;
	if (!g->core->init(g->core)) {
		free(g->core);
		free(g);
		*error = SIMGBA_INIT_FAILED;
		return NULL;
	}
	g->rom = malloc(rom_size);
	memcpy(g->rom, rom, rom_size);
	g->rom_size = rom_size;
	struct VFile* vf = VFileFromConstMemory(g->rom, rom_size);
	if (!vf || !g->core->loadROM(g->core, vf)) {
		if (vf) {
			vf->close(vf);
		}
		g->core->deinit(g->core);
		free(g->rom);
		free(g);
		*error = SIMGBA_BAD_ROM;
		return NULL;
	}
	g->pixels = calloc(240 * 160, sizeof(uint32_t));
	g->core->setVideoBuffer(g->core, (mColor*) g->pixels, 240);
	g->core->rtc.override = RTC_FAKE_EPOCH;
	g->core->rtc.value = 0;
	g->core->reset(g->core);
	g->rendering = 1;
	*error = SIMGBA_OK;
	return g;
}

static void free_hits(struct SimGba* g) {
	for (size_t i = 0; i < g->hit_count; ++i) {
		free(g->hits[i].ram);
	}
	g->hit_count = 0;
}

void simgba_free(struct SimGba* g) {
	if (!g) {
		return;
	}
	free_hits(g);
	free(g->hits);
	free(g->parity_ranges);
	free(g->parity_edges);
	free(g->parity_calls);
	g->core->deinit(g->core);
	free(g->pixels);
	free(g->rom);
	free(g);
}

void simgba_run_frame(struct SimGba* g) {
	struct SimGba* outer = running;
	running = g;
	g->core->runFrame(g->core);
	running = outer;
}

void simgba_set_keys(struct SimGba* g, uint16_t keys) {
	g->core->setKeys(g->core, keys);
}

// The renderer draws nothing while off (mGBA's frameskip with a very long skip). Emulation does
// not depend on it.
void simgba_set_rendering(struct SimGba* g, int on) {
	struct GBA* gba = board(g);
	g->rendering = on;
	if (on) {
		gba->video.frameskip = 0;
		gba->video.frameskipCounter = 0;
	} else {
		gba->video.frameskip = 0x3fffffff;
		gba->video.frameskipCounter = 0x3fffffff;
	}
}

const uint32_t* simgba_pixels(struct SimGba* g) {
	return g->pixels;
}

// Writes the state into `out` if it fits in `capacity`; returns its size either way (0 on failure).
size_t simgba_save_state(struct SimGba* g, uint8_t* out, size_t capacity) {
	struct VFile* vf = VFileMemChunk(NULL, 0);
	if (!vf) {
		return 0;
	}
	size_t size = 0;
	if (mCoreSaveStateNamed(g->core, vf, SAVE_STATE_FLAGS)) {
		size = (size_t) vf->size(vf);
		if (size <= capacity) {
			vf->seek(vf, 0, SEEK_SET);
			if (vf->read(vf, out, size) != (ssize_t) size) {
				size = 0;
			}
		}
	}
	vf->close(vf);
	return size;
}

int simgba_load_state(struct SimGba* g, const uint8_t* data, size_t size) {
	if (size == 0) {
		return 0;
	}
	struct VFile* vf = VFileFromConstMemory(data, size);
	if (!vf) {
		return 0;
	}
	int ok = mCoreLoadStateNamed(g->core, vf, SAVE_STATE_FLAGS);
	vf->close(vf);
	if (ok && !g->rendering) {
		simgba_set_rendering(g, 0);
	}
	return ok;
}

uint8_t* simgba_ewram(struct SimGba* g) {
	return (uint8_t*) board(g)->memory.wram;
}

uint8_t* simgba_iwram(struct SimGba* g) {
	return (uint8_t*) board(g)->memory.iwram;
}

uint8_t* simgba_io(struct SimGba* g) {
	return (uint8_t*) board(g)->memory.io;
}

const uint8_t* simgba_rom(struct SimGba* g, size_t* size) {
	*size = board(g)->memory.romSize;
	return (const uint8_t*) board(g)->memory.rom;
}

// Patch the in-memory ROM (copy-on-write inside mGBA; never the file).
void simgba_patch_rom(struct SimGba* g, uint32_t offset, const uint8_t* data, size_t length) {
	for (size_t i = 0; i < length; ++i) {
		GBAPatch8(board(g)->cpu, 0x08000000 + offset + (uint32_t) i, (int8_t) data[i], NULL);
	}
}

// The ARM registers r0-r15 and CPSR (for debugging).
void simgba_registers(struct SimGba* g, uint32_t* out17) {
	struct ARMCore* cpu = board(g)->cpu;
	for (int i = 0; i < 16; ++i) {
		out17[i] = (uint32_t) cpu->gprs[i];
	}
	out17[16] = cpu->cpsr.packed;
}

// splitmix64
static uint64_t hook_rng_next(struct SimGba* g) {
	uint64_t z = (g->hook_rng += 0x9E3779B97F4A7C15ull);
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ull;
	z = (z ^ (z >> 27)) * 0x94D049BB133111EBull;
	return z ^ (z >> 31);
}

static uint8_t* ram_at(struct GBA* gba, uint32_t address, uint32_t length) {
	switch (address >> 24) {
	case 0x02:
		if ((address & 0xFFFFFF) + length <= GBA_SIZE_EWRAM) {
			return (uint8_t*) gba->memory.wram + (address & 0xFFFFFF);
		}
		break;
	case 0x03:
		if ((address & 0xFFFFFF) + length <= GBA_SIZE_IWRAM) {
			return (uint8_t*) gba->memory.iwram + (address & 0xFFFFFF);
		}
		break;
	}
	return NULL;
}

static int parity_caller(struct SimGba* g, uint32_t lr) {
	size_t lo = 0, hi = g->parity_range_count;
	while (lo < hi) {
		size_t mid = (lo + hi) / 2;
		if (lr < g->parity_ranges[2 * mid]) {
			hi = mid;
		} else if (lr >= g->parity_ranges[2 * mid + 1]) {
			lo = mid + 1;
		} else {
			return 1;
		}
	}
	return 0;
}

static void log_parity(struct SimGba* g, uint32_t lr, uint32_t value, uint32_t taken) {
	if (!g->parity_log) {
		return;
	}
	if (g->parity_call_count == g->parity_call_capacity) {
		size_t capacity = g->parity_call_capacity ? g->parity_call_capacity * 2 : 256;
		struct ParityCall* calls = realloc(g->parity_calls, capacity * sizeof(*calls));
		if (!calls) {
			return;
		}
		g->parity_calls = calls;
		g->parity_call_capacity = capacity;
	}
	struct ParityCall* c = &g->parity_calls[g->parity_call_count++];
	c->lr = lr;
	c->value = value;
	c->frame = (uint32_t) board(g)->video.frameCounter;
	c->taken = taken;
}

static void run_hook(struct SimGba* g, struct ARMCore* cpu, size_t index) {
	struct Hook* h = &g->hooks[index];
	struct GBA* gba = board(g);
	if (h->kind == HOOK_PARITY) {
		uint32_t lr = (uint32_t) cpu->gprs[ARM_LR] & ~1u;
		uint8_t* p = ram_at(gba, h->arg, 4);
		if (!p) {
			return;
		}
		if (!parity_caller(g, lr)) {
			uint32_t now;
			memcpy(&now, p, 4);
			g->parity_noise++;
			log_parity(g, lr, now, 0);
			return;
		}
		// The same arithmetic as the native engine's (gen3_native::rng).
		uint64_t z = hook_rng_next(g);
		uint32_t v = (uint32_t) (z >> 32);
		if (g->parity_edge_count && (z & 1) == 0) {
			uint32_t r = g->parity_edges[(uint32_t) (z >> 1) % g->parity_edge_count];
			uint32_t x = (r << 16) | ((uint32_t) (z >> 16) & 0xFFFF);
			v = (x - 24691u) * LCG_INV;
		}
		memcpy(p, &v, 4);
		log_parity(g, lr, v, 1);
		return;
	}
	if (h->kind == HOOK_RESEED) {
		uint8_t* p = ram_at(gba, h->arg, 4);
		if (p) {
			uint32_t v = (uint32_t) (hook_rng_next(g) >> 32);
			memcpy(p, &v, 4);
		}
		return;
	}
	if (g->hit_count == g->hit_capacity) {
		size_t capacity = g->hit_capacity ? g->hit_capacity * 2 : 64;
		struct Hit* hits = realloc(g->hits, capacity * sizeof(*hits));
		if (!hits) {
			return;
		}
		g->hits = hits;
		g->hit_capacity = capacity;
	}
	uint8_t* ram = malloc(HIT_RAM_SIZE);
	if (!ram) {
		return;
	}
	memcpy(ram, gba->memory.wram, GBA_SIZE_EWRAM);
	memcpy(ram + GBA_SIZE_EWRAM, gba->memory.iwram, GBA_SIZE_IWRAM);
	struct Hit* hit = &g->hits[g->hit_count++];
	hit->hook = (uint32_t) index;
	hit->ram = ram;
	for (int i = 0; i < 16; ++i) {
		hit->registers[i] = (uint32_t) cpu->gprs[i];
	}
	// The address of the hooked instruction, not the pipeline's PC.
	hit->registers[15] = h->address;
	hit->registers[16] = cpu->cpsr.packed;
}

static void hook_bkpt16(struct ARMCore* cpu, int immediate) {
	struct SimGba* g = running;
	if (g && immediate == HOOK_IMMEDIATE && cpu->executionMode == MODE_THUMB) {
		// The PC reads two instructions ahead of the one executing.
		uint32_t address = (uint32_t) cpu->gprs[ARM_PC] - 4;
		for (size_t i = 0; i < g->hook_count; ++i) {
			if (g->hooks[i].address == address) {
				run_hook(g, cpu, i);
				ARMRunFake(cpu, g->hooks[i].original);
				return;
			}
		}
	}
	if (g && g->default_bkpt16) {
		g->default_bkpt16(cpu, immediate);
	}
}

// Hook the Thumb instruction at `address` (in ROM). Returns the hook's index, or -1.
int simgba_add_hook(struct SimGba* g, uint32_t address, uint32_t kind, uint32_t arg) {
	struct GBA* gba = board(g);
	address &= ~1u;
	if (g->hook_count >= MAX_HOOKS || address < 0x08000000 || (address & 0x01FFFFFF) + 2 > gba->memory.romSize) {
		return -1;
	}
	for (size_t i = 0; i < g->hook_count; ++i) {
		if (g->hooks[i].address == address) {
			return -1;
		}
	}
	if (gba->cpu->irqh.bkpt16 != hook_bkpt16) {
		g->default_bkpt16 = gba->cpu->irqh.bkpt16;
		gba->cpu->irqh.bkpt16 = hook_bkpt16;
	}
	int16_t old = 0;
	GBAPatch16(gba->cpu, address, (int16_t) (0xBE00 | HOOK_IMMEDIATE), &old);
	struct Hook* h = &g->hooks[g->hook_count];
	h->address = address;
	h->original = (uint16_t) old;
	h->kind = kind;
	h->arg = arg;
	return (int) g->hook_count++;
}

// Put every hooked instruction back.
void simgba_clear_hooks(struct SimGba* g) {
	struct GBA* gba = board(g);
	while (g->hook_count > 0) {
		struct Hook* h = &g->hooks[--g->hook_count];
		GBAPatch16(gba->cpu, h->address, (int16_t) h->original, NULL);
	}
}

void simgba_seed_hooks(struct SimGba* g, uint64_t seed) {
	g->hook_rng = seed;
}

// Where the hooks' RNG stands (not part of a save state: a restored state needs it put back).
uint64_t simgba_hook_rng(struct SimGba* g) {
	return g->hook_rng;
}

// The parity hooks' caller ranges: `count` sorted, disjoint [start, end) pairs.
void simgba_set_parity_ranges(struct SimGba* g, const uint32_t* pairs, size_t count) {
	free(g->parity_ranges);
	g->parity_ranges = NULL;
	g->parity_range_count = 0;
	if (count) {
		g->parity_ranges = malloc(count * 2 * sizeof(uint32_t));
		memcpy(g->parity_ranges, pairs, count * 2 * sizeof(uint32_t));
		g->parity_range_count = count;
	}
}

// Boundary values for test streams (none: the plain stream).
void simgba_set_parity_edges(struct SimGba* g, const uint16_t* edges, size_t count) {
	free(g->parity_edges);
	g->parity_edges = NULL;
	g->parity_edge_count = 0;
	if (count) {
		g->parity_edges = malloc(count * sizeof(uint16_t));
		memcpy(g->parity_edges, edges, count * sizeof(uint16_t));
		g->parity_edge_count = count;
	}
}

void simgba_set_parity_log(struct SimGba* g, int on) {
	g->parity_log = on;
}

// The logged parity calls since the last call (each as lr, value, frame, taken); returns how many
// there were, copying them when they fit in `capacity`, and clears the log.
size_t simgba_take_parity_calls(struct SimGba* g, uint32_t* out4, size_t capacity) {
	size_t n = g->parity_call_count;
	if (n <= capacity) {
		for (size_t i = 0; i < n; ++i) {
			out4[4 * i] = g->parity_calls[i].lr;
			out4[4 * i + 1] = g->parity_calls[i].value;
			out4[4 * i + 2] = g->parity_calls[i].frame;
			out4[4 * i + 3] = g->parity_calls[i].taken;
		}
		g->parity_call_count = 0;
	}
	return n;
}

uint64_t simgba_parity_noise(struct SimGba* g) {
	return g->parity_noise;
}

size_t simgba_hit_count(struct SimGba* g) {
	return g->hit_count;
}

// Hit `index`: which hook, its registers (17 words), and RAM (EWRAM then IWRAM) copied into `ram`.
int simgba_hit(struct SimGba* g, size_t index, uint32_t* registers17, uint8_t* ram) {
	if (index >= g->hit_count) {
		return -1;
	}
	struct Hit* hit = &g->hits[index];
	memcpy(registers17, hit->registers, sizeof(hit->registers));
	memcpy(ram, hit->ram, HIT_RAM_SIZE);
	return (int) hit->hook;
}

void simgba_clear_hits(struct SimGba* g) {
	free_hits(g);
}

// Replace the cartridge's save data (a battery save file) and power-cycle, so the game boots with it.
int simgba_boot_with_savedata(struct SimGba* g, const uint8_t* data, size_t size) {
	if (!g->core->savedataRestore(g->core, data, size, false)) {
		return 0;
	}
	g->core->reset(g->core);
	if (!g->rendering) {
		simgba_set_rendering(g, 0);
	}
	return 1;
}

// The cartridge's save data as the game last wrote it. Returns its size (0 if none); copies it into
// `out` when it fits in `capacity`.
size_t simgba_savedata(struct SimGba* g, uint8_t* out, size_t capacity) {
	void* data = NULL;
	size_t size = g->core->savedataClone(g->core, &data);
	if (data && size <= capacity) {
		memcpy(out, data, size);
	}
	free(data);
	return size;
}
