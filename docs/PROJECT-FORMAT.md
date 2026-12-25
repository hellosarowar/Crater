# The `.ctr` project format

A `.ctr` file is plain UTF-8 JSON. Crater writes it with **Save .ctr** and reads it
with **Open .ctr**. Nothing else in the app depends on the file, so you can edit it
by hand.

## Example

```json
{
  "format": "crater-project",
  "version": 1,
  "script": "flange = box(4, 2, 0.4)\n  | cut(cyl(0.5, 1))\n",
  "camera": {
    "yaw": 0.7,
    "pitch": 0.45,
    "dist": 6.73,
    "fov": 45.0,
    "locked": false
  },
  "object_rotation_deg": [0.0, 0.0, 0.0],
  "auto_spin": false,
  "display": {
    "grid": true,
    "wireframe": false,
    "smooth": false,
    "render_scale": 1.0,
    "model_color": [196, 200, 210],
    "bg_top": [48, 52, 62],
    "bg_bottom": [20, 22, 28]
  },
  "export_path": "C:\\Users\\you\\AppData\\Local\\Temp\\crater\\crater_export.obj"
}
```

## Fields

| Key | Type | Meaning |
| --- | --- | --- |
| `format` | string | Must be `crater-project`. Any other value is refused on open. |
| `version` | number | Format version. Currently `1`. |
| `script` | string | The Sculta-Pipe code, newlines as `\n`. |
| `camera.yaw`, `camera.pitch` | number | Orbit angles in radians. |
| `camera.dist` | number | Distance from the camera to the model centre, in model units. |
| `camera.fov` | number | Vertical field of view in degrees. |
| `camera.locked` | bool | `true` = **Fix camera position** is on. |
| `object_rotation_deg` | array of 3 numbers | Object rotation in degrees, order X, Y, Z. |
| `auto_spin` | bool | **Auto spin Y** state. |
| `display.grid` | bool | Draw the world grid. |
| `display.wireframe` | bool | Draw triangle edges. |
| `display.smooth` | bool | Smooth shading instead of flat. |
| `display.render_scale` | number | 0.4 to 1.5; higher is sharper and slower. |
| `display.model_color`, `display.bg_top`, `display.bg_bottom` | array of 3 numbers | RGB, 0 to 255. |
| `export_path` | string | Path shown in the Export box. |

## Rules

- Missing keys keep the current value, so an old file still opens.
- Wrong types are ignored for that key only.
- A file with `format` not equal to `crater-project`, or with broken JSON, shows an
  error in the status line and changes nothing.
- Opening a project runs **Evaluate** straight away, so the window shows the saved
  model. If the MCP server is not running then, the settings still load.
- Windows paths use double backslashes in JSON (`"C:\\temp\\a.obj"`).
