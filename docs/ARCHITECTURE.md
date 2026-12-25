# How Crater works

Crater is a thin GUI on top of one protocol: MCP over stdio. Crater never links
Sculta's geometry code. It starts `sculta-mcp.exe` as a child process, writes JSON
lines to its stdin and reads JSON lines from its stdout.

```
+------------------------------- crater.exe -------------------------------+
|  egui window (src/app.rs)                                                 |
|    Script panel -> MCP call "eval"  -> OBJ on disk -> mesh (src/mesh.rs)   |
|    Camera / rotation -> software rasterizer (src/viewport.rs) -> texture  |
|    Export buttons -> MCP call "export"                                    |
|  MCP client (src/mcp.rs)                                                  |
+------------------------------------+--------------------------------------+
                                     | stdin/stdout, one JSON object per line
                         +-----------v-----------+
                         |   sculta-mcp.exe      |  (upstream, unmodified)
                         |  eval / inspect /     |
                         |  tx / export          |
                         +-----------------------+
```

## Session start

1. `src/mcp.rs` finds the server: `CRATER_MCP_PATH`, then the folder of
   `crater.exe`, then the current folder, then `upstream/sculta/target/release`
   and `dist` (for development).
2. Crater starts it with hidden console (`CREATE_NO_WINDOW` on Windows).
3. Crater sends `initialize`, then the notification `notifications/initialized`,
   then `tools/list`. The tool names appear in the log line `MCP ready (...)`.
   A failed start is reported in the Server box, and **Reconnect** retries.

## One frame of work

1. **Evaluate** sends:

   ```json
   { "code": "...", "strict": true, "scene": true, "inline": false,
     "out": ["%TEMP%\\crater\\crater_preview.obj"] }
   ```

   `strict` makes the server roll back a failed script. `scene` exports all parts
   in one file. `inline: false` keeps the reply text small.
2. The reply `content` array holds text entries; Crater copies them into the MCP
   log and the status line, and stops on `isError`.
3. Crater reads the OBJ, builds triangle and normal arrays, and reframes the
   camera to the model size.
4. The viewport marks itself dirty and redraws.

Export is the same round trip with the `export` tool and the path from the Export
box.

## The renderer

`src/viewport.rs` contains a small CPU rasterizer. There is no GPU work in the 3D
view, so the picture is the same on any machine and the app works on remote
desktops:

- perspective projection with a simple camera basis (no matrix library),
- z-buffer with 1/depth, edge-function triangle fill,
- one directional light, ambient term and a small specular highlight,
- flat normals from the mesh, or averaged vertex normals when **Smooth** is on,
- line drawing for the grid, the axes and the wireframe, with a depth bias so grid
  lines sink behind surfaces and wire edges float in front,
- output is RGBA bytes; egui uploads them as a texture each redraw.

Object rotation is applied in the renderer only (`apply_rot`), so exports keep the
original orientation.

## Files

| File | Role |
| --- | --- |
| `src/main.rs` | window setup, icon, `--selftest`, `--project-check` |
| `src/app.rs` | all panels, state, MCP calls, `.ctr` save/open, texture upload |
| `src/mcp.rs` | JSON-RPC client, base64 decoder, server discovery |
| `src/mesh.rs` | OBJ reader, triangle mesh, normals, bounds |
| `src/viewport.rs` | camera, rasterizer, grid |
| `installer/` | setup EXE (Rust) and MSI (WiX) |

## Self-tests

`crater.exe --selftest out.png` runs the whole chain without a window: start the
server, eval the default part, export OBJ and STL, render two extra views
(`out_orbit.png`, `out_rot.png`) and write PNG files. `crater.exe --project-check
file.ctr` saves a project, reads it back and compares every field.
