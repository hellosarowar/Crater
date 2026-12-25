# Changelog

## 0.1.1

- Object rotation: Rotate X/Y/Z sliders, **Reset rotation**, **Auto spin Y**.
- Camera: **Fix camera position** lock, preset views (Iso, Front, Back, Left,
  Right, Top, Bottom), field-of-view slider.
- Projects: **Save .ctr** / **Open .ctr** store the script, camera, rotation,
  display settings and export path in one JSON file.
- App logo: icon in the window title bar, in `crater.exe`, in `Crater-Setup.exe`,
  and as the MSI product icon.
- New installer: `Crater-0.1.1.msi` (WiX, x64, per-user).
- `--project-check` self-test for the `.ctr` round trip.

## 0.1.0

- First release.
- MCP client over stdio: `initialize`, `tools/list`, `eval`, `export`.
- Script panel with five samples.
- Live 3D viewport with a CPU rasterizer: orbit, pan, zoom, grid, wireframe,
  smooth shading, colours, render scale.
- Export buttons for OBJ, STL, GLB, 3MF, STEP and PNG.
- MCP log panel.
- `Crater-Setup-0.1.1.exe` style setup with shortcuts, uninstall entry and
  silent mode.
- `--selftest` headless check.
