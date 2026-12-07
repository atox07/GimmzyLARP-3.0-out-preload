# GIMZZY larp V4

A modified build of **larp**, itself a modified version of
[VIctory](https://github.com/Marvisak/VIctory): a Rust compatibility layer that
runs the Xbox Series build 1.0.2.1 of GTA VI natively on Windows from files the
user supplies.

**This repository contains no game files or assets, and none will be provided.**
You need your own copy of the game. It is not affiliated with or endorsed by
Rockstar Games, Take-Two, Microsoft, NVIDIA, AMD or Intel.

## What this build adds

- Keyboard and mouse, with key rebinding in the F10 menu
- DLSS and frame generation options
- Native ultrawide and first person view
- F9 performance panel: full, small (FPS and frame-generated FPS), or off
- Fixes merged from larp pull requests and community forks

## Status

Experimental. Many changes are not yet tested in game. Expect crashes and
graphics bugs, and back up your saves. Developed on an NVIDIA RTX 4070 Ti SUPER;
AMD and Intel are untested.

## Credits

- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and its
  contributors is the base of everything here. Licensed GPL-3.0-or-later; so
  is this fork.
- **[XCL](https://github.com/ivall/xcl)** by ivall and its contributors
  (GPL-2.0-only) was used as a reference for how the same title behaves under
  another layer. Fixes inspired by it were written anew in VIctory's code.
- **[Darner](https://git.gtahub.st/TrustNo1/Darner)** by TrustNo1 and its
  contributors (GPL-3.0) is the source of the mouse and keyboard support:
  the bindings, the 1:1 look hook and the map and menu hooks were ported
  from its v2026.12.04.01 release.
- Also: larpcity/larp and its pull request authors, CNF (Oryx89),
  larp-dilih (RicerBoy), DelusionFix (DelusionalWizard), SAS CNF launcher
  (SASKOMANDO), larp-amd (iceboerg00) and larp-weather-fix (sov87).

## Building

Requirements: Windows 10/11 x64, Rust (pinned in `rust-toolchain.toml`), a
C++17 compiler, and `dxc` (the one `DXC` names, else the newest of the Windows
Kits, else `dxc` on the path).

```powershell
cargo build --release -p larp
target\release\larp.exe run <game dir>\<the title's exe> --execute
```

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
