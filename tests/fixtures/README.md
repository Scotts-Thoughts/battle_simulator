# Test fixtures

Save states and saves here are generated from your own ROM and save, and are git-ignored.
Rebuild them with:

```powershell
# your Nidorina save, continued to the overworld next to Red (copy of supershuckie 2's v2.2.1 default.sav)
battlesim fixture --sav tests\fixtures\crystal-v2.2.1.sav --out tests\fixtures\nidorina-red.save_state
# same spot, party replaced
battlesim fixture --sav tests\fixtures\crystal-v2.2.1.sav --mon "Jigglypuff:78:Curse,Return,Rest,Attract:Leftovers" --out tests\fixtures\jigglypuff-red.save_state
battlesim fixture --sav tests\fixtures\crystal-v2.2.1.sav --mon "Nidorino:78:Return,Horn Drill,Rain Dance,Thunder:Leftovers" --out tests\fixtures\nidorino-red.save_state
```

The emulator tests in `crates/sim/tests` do not need any of these: they build their own
fixtures from a new game.
