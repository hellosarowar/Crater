Crater 0.1.2 - a desktop viewport for the Sculta 3D modeling engine
====================================================================

Crater is a free, open-source GUI front end for Sculta
(github.com/wrong-nebula/sculta). It is a lightweight Blender alternative
and Sculta alternative for parametric 3D modeling on Windows: write code,
see the part live, rotate and inspect it, then export to OBJ, STL, GLB,
3MF, STEP or PNG.

Sculta itself has no window: it is a headless modeling engine that speaks
MCP (Model Context Protocol). Crater is an MCP client with a live 3D view.

Files in this folder
--------------------
crater.exe        the app
sculta-mcp.exe    the Sculta MCP server, started by Crater (do not delete)

Using it
--------
1. Start Crater from the Start Menu or the desktop shortcut.
2. Write Sculta-Pipe code in the Script box on the left, for example:

     part = box(2, 2, 2)
       | mat("steel", color=(0.7, 0.72, 0.78), metallic=0.6, roughness=0.4)

3. Press Evaluate. Crater asks the MCP server to run the script and to
   export the result as OBJ, then draws the model.
4. Drag with the left mouse button to orbit, drag with the right button
   to pan, and roll the wheel to zoom.
5. Camera: tick "Fix camera position" to lock the camera where it is, or
   press a preset (Iso, Front, Back, Left, Right, Top, Bottom). While the
   camera is locked, turn the object with Rotate X / Y / Z instead.
6. Object rotation: Rotate X, Rotate Y, Rotate Z sliders (-180..180),
   Reset rotation, and Auto spin Y.
7. Display: grid, wireframe, smooth shading, colours, render scale.
8. Export buttons send an MCP "export" call: OBJ, STL, GLB, 3MF, STEP, PNG.
   Change the path in the Export box before you press one.
9. Save .ctr / Open .ctr keep the whole project in one file: the script,
   camera (yaw, pitch, distance, fov, lock), object rotation, display
   settings and the export path. The default file is
   Documents\Crater\project.ctr.
10. The MCP log at the bottom shows every server reply.

If the app says "sculta-mcp missing"
------------------------------------
Keep sculta-mcp.exe in the same folder as crater.exe, or set the
environment variable CRATER_MCP_PATH to the full path of sculta-mcp.exe
and press Reconnect.

Keywords
--------
Blender alternative, Sculta alternative, 3D modeling software, parametric
CAD, Rust GUI, desktop 3D viewport, open source 3D modeller, MCP client,
Sculta viewport, STL export, OBJ export, GLB export, STEP export, 3MF
export, Windows 3D app.

Licence
-------
Crater is GPL-3.0-or-later, because it bundles sculta-mcp, which is
GPL-3.0-or-later. Source: github.com/wrong-nebula/sculta
