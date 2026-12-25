# Credits and legal notice

## Sculta

Crater is a user interface for **Sculta**, a headless pure-Rust 3D modeling
engine by the wrong-nebula project:

- Source: <https://github.com/wrong-nebula/sculta>
- Licence: GNU General Public License v3.0 or later (GPL-3.0-or-later)
- Version bundled in `dist/`: `sculta-mcp 0.5.1`

Crater does not change Sculta. It starts the unmodified `sculta-mcp` server as a
child process and talks to it over the MCP stdio protocol. `sculta-mcp.exe` is
compiled from the upstream source at the tag `v0.5.1`, with no local patches.

Crater is not affiliated with, endorsed by, or supported by the Sculta authors.

Because Crater bundles a GPL-3.0-or-later program, Crater itself is released under
GPL-3.0-or-later. The full licence text is in [LICENSE](LICENSE). The complete
source code of Crater is this repository, including everything needed to rebuild
`crater.exe`, `sculta-mcp.exe`, the setup EXE and the MSI.

## Names and trademarks

- **Sculta** is the name of the upstream project. It is used here only to describe
  what Crater works with.
- **Blender** is a trademark of the Blender Foundation. Crater is not Blender and
  is not related to the Blender Foundation.
- **Windows**, **Microsoft**, **MSI** and **WiX** are marks of their owners. They
  are named only to describe the build output and the tools used.
- **Rust** is a trademark of the Rust Foundation.

No claim is made to those names, logos or marks.

## Third-party code linked into `crater.exe`

All are used under their own licences (MIT / Apache-2.0 / Zlib style). They are
listed in full by `cargo tree`; the main ones are:

| Crate | Role | Licence |
| --- | --- | --- |
| `eframe`, `egui` | window, widgets, text, textures | MIT OR Apache-2.0 |
| `glow`, `winit`, `glutin` | OpenGL context and windowing (via eframe) | MIT / Apache-2.0 |
| `png` | PNG encode/decode for the icon and self-test | MIT OR Apache-2.0 |
| `serde_json` | MCP messages and `.ctr` files | MIT OR Apache-2.0 |

## Icons

`assets/icon.ico`, `assets/icon.png`, `assets/icon-256.png` and
`assets/icon-1024.png` are the Crater logo supplied for this project. They are
released under the same GPL-3.0-or-later licence as the rest of the repository.

## Build tools (not bundled)

- Rust / Cargo
- WiX Toolset v5 (`wix` dotnet tool) for the MSI
- MiNGW `windres` for embedding the icon resource

## What GPL-3.0-or-later means for you

- You can use, study, share and change Crater.
- If you share Crater or a changed version, you must also provide the source under
  GPL-3.0-or-later and keep the copyright and licence notices.
- There is no warranty.
