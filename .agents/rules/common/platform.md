# Platform Constraints

> On-demand (T1.8). Read before touching build files, native deps, or anything platform-specific.

## Linux is the standard-mode platform (D16/D18)

- Standard mode on Linux is **CefBackend**; wry-on-Linux is retired. win/mac keep wry (D18).
- `pixi.toml` declares `platforms = ["linux-64"]` today. Adding `win-64` / `osx-*` **cannot**
  resolve while `gtk3` and the CEF distribution are in the dependency set — the trigger for
  multi-platform work is the winmac-wry slice, not a manifest edit.
- **glibc wall**: webkit2gtk cannot be added to the pixi env (glibc mismatch). Do not try to
  "fix" a missing webkit by adding a package; CEF is the Linux answer.

## Native deps come from pixi, not apt

- CEF build/runtime deps (`gtk3`, `cmake`, `ninja`, `pkg-config`) are pixi packages (D18), so a
  fresh machine needs no sudo. A change that requires apt means the dependency belongs in
  `pixi.toml` instead.
- Runtime library path for a locally built CEF: `LD_LIBRARY_PATH=$PWD/target/debug` (see
  `AGENTS.md` COMMANDS).

## Shell entry differs per namespace

- Root: `./omnilet.sh <task>` (or `pixi run <task>`). Inside `PolyOrch/`: its own `pixi.toml`.
- Never pass a PolyOrch task name to `./omnilet.sh` — it is a pass-through to this repo's
  manifest. See `.agents/shell/entry.md`.

## Windows

- `omnilet.bat` / `pixi.ps1` mirror the Unix front door. They are **syntax-verified only** until a
  Windows machine runs them — never cite them as working.
