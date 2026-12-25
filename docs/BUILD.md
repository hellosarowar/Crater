# Building Crater

## What you need

| Tool | Why | Notes |
| --- | --- | --- |
| Rust + Cargo (1.82 or newer) | build `crater` and the setup EXE | `rustup` |
| C toolchain for linking | Rust needs a linker | MSVC Build Tools, or a Rust GNU toolchain with MiNGW |
| `windres` | embeds `assets/icon.ico` in both exes | part of MiNGW |
| Git | clone the Sculta source | |
| WiX Toolset v5 | builds the MSI | `dotnet tool install --global wix --version 5.0.2` |
| .NET SDK 6+ | runs the `wix` tool | |

WiX v6 and v7 ask you to accept the paid Open Source Maintenance Fee before they
build. Use v5 for a free build, as `build.sh` does.

## Steps

```bash
cd Crater
git clone --depth 1 https://github.com/wrong-nebula/sculta.git upstream/sculta
bash build.sh
```

`build.sh` does four things:

1. Builds `sculta-mcp` from `upstream/sculta` (release, first run only; about three
   minutes, it is a large crate).
2. Builds `crater` (release).
3. Copies `crater.exe`, `sculta-mcp.exe`, `README.txt` and `icon.ico` into `dist/`
   and `installer/payload/`, builds the setup EXE from `installer/`, and copies it
   to `dist/Crater-Setup-0.1.1.exe`.
4. Builds the MSI from `installer/wix/crater.wxs` with `wix build -arch x64`.

Output in `dist/`:

| File | Size (about) |
| --- | --- |
| `crater.exe` | 7.4 MB |
| `sculta-mcp.exe` | 6.9 MB |
| `Crater-Setup-0.1.2.exe` | 15 MB |
| `Crater-0.1.2.msi` | 5.3 MB |

## Toolchain note

On this machine there is no MSVC linker, so `build.sh` uses
`+stable-x86_64-pc-windows-gnu`. On a machine with Visual Studio Build Tools, drop
that flag (set `TC=""` in the script) and the normal MSVC toolchain is used:
`build.rs` then skips windres, and you embed the icon another way (for example
`embed-resource`).

`build.rs` finds `windres` or `x86_64-w64-mingw32-windres` in `PATH` and compiles
`assets/crater.rc` (`1 ICON "icon.ico"`) to an object file, then adds it with
`cargo:rustc-link-arg-bins`. Without windres the exe builds fine but has the
default icon.

## The two installers

**Setup EXE** (`installer/src/main.rs`, Rust, no dependencies): the payload exes
are embedded with `include_bytes!`, so rebuild it after `crater.exe` changes.
It copies the files to `%LOCALAPPDATA%\Programs\Crater`, copies itself there as
`uninstall.exe`, makes a desktop shortcut and a Start Menu folder, and writes the
`HKCU\...\Uninstall\Crater` entry. The shortcuts and registry rows are made with
one short PowerShell call each. `--silent` hides the message boxes.
`uninstall.exe --uninstall` copies itself to `%TEMP%` first, because a running exe
cannot delete its own folder.

**MSI** (`installer/wix/crater.wxs`, WiX v4 schema, x64, per-user):
`LocalAppDataFolder\Programs\Crater` as the target, a component per file, desktop
and Start Menu shortcuts on the main exe, `MajorUpgrade` for version changes, and
the logo as `ARPPRODUCTICON`. Test install: `msiexec /i dist\Crater-0.1.2.msi /qn
/l*v msi.log`.

## Version bump

Change the version in `Cargo.toml`, `installer/Cargo.toml`, `const VERSION` in
`installer/src/main.rs`, `Package@Version` in `installer/wix/crater.wxs`, `VER` in
`build.sh`, and `README.txt`.

## Cross-platform (Linux and macOS)

Crater builds on Linux and macOS with the same `cargo build --release`, after
cloning Sculta into `upstream/sculta` and building `sculta-mcp`. The Windows
installer, MSI and setup EXE are Windows-only; on Linux and macOS the release
ships a plain archive:

- `Crater-linux-x86_64.tar.gz`: `crater`, `sculta-mcp`, a `.desktop` entry.
- `Crater-macos-x86_64.zip` / `.dmg`: `Crater.app` bundle with `crater` and
  `sculta-mcp` inside `Contents/MacOS`.

A GitHub Actions workflow (`.github/workflows/build.yml`) builds all three
operating systems on every tag push and attaches the archives to the GitHub
release. `find_server()` in `mcp.rs` already looks next to the executable, so
`sculta-mcp` is found inside the bundle or archive without extra setup.

## Checks

```bash
# builds and runs without a window
CRATER_MCP_PATH=upstream/sculta/target/release/sculta-mcp.exe \
  ./target/release/crater.exe --selftest out.png

# .ctr round trip
./target/release/crater.exe --project-check test.ctr
```

`--selftest` reads `selftest.crs` from the current folder if it exists, so you can
try your own script.
