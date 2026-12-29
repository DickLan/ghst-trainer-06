# Third-party material in GHST Trainer 06

## Changes in 06 R4 (2026-12-29)

- [GHST Trainer v0.5.9](https://github.com/ghstace/ghst-trainer/tree/v0.5.9), GPL-3.0-or-later. The 06 contributors adapted the automatic repair and ambient density controls to the existing story-mode menu. See `game_actions/more.rs` and `game_actions/nat.rs`.
- [ScriptHook VI NativeDB](https://github.com/modpapi/scripthook-vi), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The vehicle retention and condition checks in `game_actions/garage08.rs` and `game_actions/nat.rs` use additional names, identifiers and signatures from the database referenced in [NOTICE.md](NOTICE.md). The 06 contributors selected and organized the entries for this release.

## Notices carried forward from upstream v0.4.0 and later

GHST Trainer is GPL-3.0-or-later. What it takes from other projects, and under which license, is below; the older
credits (Mandy, VIper, kylepelham/El1xr, KillianG/gta6-mod-sdk, the scripthook-vi NativeDB) are in
[NOTICE.md](NOTICE.md). No code is copied from zzeerrzz/kaxus-menu (GPL-2.0-only, which can't be combined with
GPL-3.0) or from modpapi/scripthook-vi's code (no license); its NativeDB data is CC BY 4.0.

| Project | License | What GHST uses | Where |
|---|---|---|---|
| [0x000NULL/vicehook](https://github.com/0x000NULL/vicehook) (ViceHook and ViceMenu), Copyright (c) 2026 Ethan Aldrich | MIT | Which natives ViceMenu calls for each row and with which arguments (`menu/menu.cpp`, lines cited per row), its NativeDB copy `data/natives-1794606036.json` (every v0.4.0 hash and argument count is checked against it; the NativeDB data is CC BY 4.0, see below). Re-written in Rust; no C++ copied. | `crates/ghst-trainer/src/game_actions/{more,fixes,nat}.rs`, `viper.rs` (fallbacks) |
| [oakboat/gta6master](https://github.com/oakboat/gta6master), Copyright (c) 2026 gta6master contributors | MIT | The money path (offsets, request layout, batches and read-back: `src/player_progress.cpp:96-268`), the attribute rank and statistic hashes (`:17-27, 162-174`), the nitrous part and fill hashes and the breath value (`src/trainer_features.cpp`), SET_PED_CAN_RAGDOLL's hash. Re-written in Rust. | `game_actions/risky.rs`, `more.rs`, `nat.rs` |
| [tsuremen2/MandyMenu](https://github.com/tsuremen2/MandyMenu) | GPL-3.0-or-later | The model request before a spawn and the warning not to poll HAS_MODEL_LOADED off a script (`src/spawn.rs:536-552`), the health cheat's handler address (compared in the log only), the game's 6-star cap (`spawn.rs:55`). | `game_actions.rs` (spawn hold), `fixes.rs` |
| [viper-community/viper](https://github.com/viper-community/viper) | GPL-3.0-or-later | As before (NOTICE.md); its cutscene force path is now also used as Skip cutscene's fallback. | `viper.rs`, `viper_port.rs` |
| NativeDB (in ViceHook's `data/` and modpapi/scripthook-vi's `names/`) | CC BY 4.0 | Native names, hashes and argument counts for build 1794606036 (1.0.2.1). | `nat.rs` |

MIT notice (ViceHook, gta6master):

> Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
> documentation files (the "Software"), to deal in the Software without restriction, including without limitation
> the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and
> to permit persons to whom the Software is furnished to do so, subject to the following conditions: The above
> copyright notice and this permission notice shall be included in all copies or substantial portions of the
> Software. THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT
> LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
> SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
> OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
> DEALINGS IN THE SOFTWARE.

## Kerosene references used by 06 (2026-12-12 and 2026-12-15)

MIT License

Copyright (c) 2026 ACDevkit and the Kerosene contributors (https://github.com/ACDevkit/Kerosene, https://kerosene.gg)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
