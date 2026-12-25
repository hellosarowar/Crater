# Crater

**Crater** is a free, open-source desktop 3D viewport and GUI for **Sculta**, a
headless 3D modeling engine written in Rust. It is a lightweight **Blender
alternative** and **Sculta alternative** for parametric 3D modeling on Windows:
write code, see the part live, rotate and inspect it, then export to OBJ, STL,
GLB, 3MF, STEP or PNG.

Crater is built in Rust with egui. It talks to Sculta only through the
`sculta-mcp` MCP server (Model Context Protocol), so the 3D view stays in sync
with the model. Sculta has no window of its own: it runs as a command line tool
and as an MCP server. Crater is the MCP client with a live 3D view, so you can
see a model while you change it.

![Crater](docs/screenshot.png)

## Features

- Write Sculta-Pipe code in the app, press **Evaluate**, and see the model at once.
  Crater sends one MCP `eval` call that runs the script and exports an OBJ, then
  draws the mesh.
- Live 3D viewport: orbit, pan and zoom by mouse, or use the sliders.
- **Fix camera position** lock and preset views: Iso, Front, Back, Left, Right,
  Top, Bottom. When the camera is locked, turn the object instead.
- Object rotation on X, Y and Z (sliders, reset, auto spin).
- Display options: grid, wireframe, smooth shading, model and sky colour, render
  scale.
- Export by MCP `export` call: OBJ, STL, GLB, 3MF, STEP, PNG.
- Project files with the `.ctr` format. A `.ctr` file keeps the script, camera
  (yaw, pitch, distance, fov, lock), object rotation, display settings and the
  export path in one JSON file.
- MCP log panel shows every reply from the server.

## Install

**Windows**

| File | What it does |
| --- | --- |
| `Crater-0.1.2.msi` | Windows Installer package. Double-click to install. |
| `Crater-Setup-0.1.2.exe` | Small self-extracting setup. Silent mode: `--silent`. |
| `crater.exe` + `sculta-mcp.exe` | Portable copy. Keep both files in one folder. |

**Linux** (x86_64)

- `Crater-linux-x86_64.tar.gz`: extract, then run `./crater` (keep `sculta-mcp` next to it).
- A `.desktop` entry is included for menu integration.

**macOS** (x86_64)

- `Crater-macos-x86_64.dmg` or `.zip`: drag `Crater.app` to Applications. `sculta-mcp` is inside the bundle.

All three platforms are built by the GitHub Actions workflow on every tag push.
See [docs/BUILD.md](docs/BUILD.md).

The installers put `crater.exe` and `sculta-mcp.exe` in
`%LOCALAPPDATA%\Programs\Crater`, add a desktop shortcut and a Start Menu entry,
and register in **Settings > Apps**.

Uninstall: **Settings > Apps**, or `uninstall.exe` in the install folder (EXE
setup only).

## Use

1. Start **Crater**.
2. Type Sculta-Pipe code in the **Script** box, for example:

   ```
   part = box(2, 2, 2)
     | mat("steel", color=(0.7, 0.72, 0.78), metallic=0.6, roughness=0.4)
   ```

3. Press **Evaluate**.
4. Left-drag to orbit, right-drag to pan, wheel to zoom.

More in [docs/USAGE.md](docs/USAGE.md). For the Sculta language itself, see the
[Sculta documentation](https://sculta.app/docs) and the
[upstream repo](https://github.com/wrong-nebula/sculta).

## Requirements

- Windows 10 or 11, Linux (x86_64) or macOS (x86_64)
- OpenGL 3.3 or newer for the window (the 3D view itself is a CPU rasterizer, so
  its picture does not depend on the graphics driver)

## Build from source

```bash
git clone --depth 1 https://github.com/wrong-nebula/sculta.git upstream/sculta
bash build.sh
```

`build.sh` builds `sculta-mcp`, builds `crater`, then packs the setup EXE and the
MSI. See [docs/BUILD.md](docs/BUILD.md).

## Documentation

| File | Content |
| --- | --- |
| [docs/USAGE.md](docs/USAGE.md) | Every control and panel |
| [docs/PROJECT-FORMAT.md](docs/PROJECT-FORMAT.md) | The `.ctr` file format |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | How Crater talks to Sculta over MCP |
| [docs/BUILD.md](docs/BUILD.md) | Toolchain, build steps, installer notes |
| [NOTICE.md](NOTICE.md) | Credits, third-party software, trademarks |
| [CHANGELOG.md](CHANGELOG.md) | Release notes |

## Keywords (for search)

Blender alternative, Sculta alternative, 3D modeling software, parametric CAD,
Rust GUI, desktop 3D viewport, open source 3D modeller, MCP client, Sculta
viewport, STL export, OBJ export, GLB export, STEP export, 3MF export, Windows
3D app.

## Licence

Crater is free software under **GPL-3.0-or-later**. See [LICENSE](LICENSE).
Crater starts and bundles `sculta-mcp`, which is also GPL-3.0-or-later, so the
same licence applies to the combined package.

## Credits

- **Sculta** by wrong-nebula: <https://github.com/wrong-nebula/sculta>
- Crater code, docs and icon: Crater contributors

Crater is an independent project. It is not made, approved or supported by the
Sculta authors, the Blender Foundation or Autodesk. See [NOTICE.md](NOTICE.md).
