# Using Crater

Crater has three parts: a control panel on the left, the 3D viewport in the
middle, and the MCP log at the bottom.

## Script panel

| Control | What it does |
| --- | --- |
| Script box | Sculta-Pipe code. Multi-line, scrolls after about 7 lines. |
| **Evaluate** | Sends the script to the MCP server (`eval`, `strict: true`, `scene: true`) and asks for an OBJ of the whole scene. On success the viewport updates. |
| **Samples** | Loads one of five ready scripts: Box, Cylinder, Sphere, Flange with holes, Beveled brick. |

`strict: true` means the server rolls the scene back if the script fails, so a
bad edit never leaves a half-built model.

## Project (.ctr)

| Control | What it does |
| --- | --- |
| Path field | Where the `.ctr` file lives. Default: `Documents\Crater\project.ctr`. |
| **Save .ctr** | Writes the current project (script, camera, rotation, display, export path). A missing extension becomes `.ctr`. |
| **Open .ctr** | Reads the file, applies every setting, then runs **Evaluate** again. |

Format details: [PROJECT-FORMAT.md](PROJECT-FORMAT.md).

## Camera

| Control | What it does |
| --- | --- |
| **Fix camera position** | Locks the camera. Mouse orbit, pan and zoom do nothing while it is on, and the yaw/pitch/distance/fov sliders are greyed out. Use it before you compare two versions of a model, or when you turn the object instead of the camera. |
| Iso, Front, Back, Left, Right, Top, Bottom | Jump to a standard view. Works with the lock: pick a preset, then lock. |
| **Frame model** | Fits the model in the view (centre of the model, distance from its size). |
| yaw, pitch, distance, fov | Exact camera values. Yaw and pitch are radians (-6.3..6.3 and -1.5..1.5), distance in model units, fov in degrees (15..90). |

Mouse: left-drag orbits, right-drag pans, wheel zooms. The wheel zooms towards the
model centre.

## Object rotation

| Control | What it does |
| --- | --- |
| Rotate X / Y / Z | Turn the object around its own centre, -180..180 degrees. Order: X, then Y, then Z. |
| **Reset rotation** | Back to 0, 0, 0. |
| **Auto spin Y** | Turns the object slowly and keeps redrawing. Good for checking a shape. |

Object rotation does not change the model: the exported files are in the original
position. It is a view-only transform, like the camera.

## Display

| Control | What it does |
| --- | --- |
| Grid | World grid on the model's floor, with red X axis and blue Z axis. The grid does not turn with the object. |
| Wire | Draws the triangle edges. |
| Smooth | Smooth (averaged) vertex normals instead of flat per-face normals. |
| render scale | Size of the software render buffer, 0.4 to 1.5 times the window. Lower is faster, higher is sharper. |
| Model / Sky top / Sky bottom | Model colour, and top and bottom colour of the background gradient. |

## Export (via MCP)

Type a path, then press a format button. Crater sends one MCP `export` call for the
whole scene. The extension of the target file chooses the format, so the buttons
only change the extension of the path.

| Button | Usual result |
| --- | --- |
| OBJ | Triangle/quad mesh for other tools |
| STL | Print slicers |
| GLB | glTF binary scene |
| 3MF | Modern print format |
| STEP | CAD B-rep (needs a closed solid) |
| PNG | Preview image rendered by Sculta itself (not by the Crater viewport) |

The viewport always uses a temporary OBJ in `%TEMP%\crater\crater_preview.obj`.

## Render (via MCP)

Renders a high-quality image of the model with the Sculta server (zero-GPU,
software). The result is shown as a small preview under the button and saved to
the path you choose.

| Control | What it does |
| --- | --- |
| Path field | Output file. `.png` for a raster image, `.svg` for a 2D blueprint. |
| Format | `png` or `svg`. |
| View | `iso`, `front`, `back`, `left`, `right`, `top`, `quad` (four orthographic views). |
| Size | Square image side in pixels: 256, 512, 1024 or 2048. |
| Mode | `shaded` (studio), `section` (cutaway), `wire` (clay + edges), `scale` (dimensions). |
| Whole scene | Render every part. Untick to render one part by name. |
| **Render** | Sends one MCP `export` call and shows the returned PNG. |

The left panel sections are collapsible: click the triangle next to a section
name to hide it. Script, Camera, Object rotation and Display are open by
default; the rest are closed.

## Server

| Control | What it does |
| --- | --- |
| Server path | Full path of `sculta-mcp.exe`. Crater finds it automatically next to `crater.exe`; you only change this if you keep it somewhere else. |
| **Reconnect** | Stops the old server process and starts a new one. |
| Status text | Connection state and the last action, for example `Eval ok in 3 ms - 408 triangles`. |

If the status says *sculta-mcp missing*, set the environment variable
`CRATER_MCP_PATH` to the full path of `sculta-mcp.exe`, restart Crater, then press
**Reconnect**.

## MCP log

Every text reply from the server, one line per entry. Errors start with `ERR`. The
panel can be resized by dragging its top edge; clear the tick box to hide the text
and keep only the status line.

## Keyboard and window

| Input | Action |
| --- | --- |
| Left-drag | Orbit |
| Right-drag | Pan |
| Wheel | Zoom |
| Title bar icon | Crater logo (embedded in the exe) |

The window opens at 1280x820 and can be resized down to 720x480.
