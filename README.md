# <img src="assets/knotter-64.png" width="44" alt=""> Knotter RS

**Created by Paul Loboda** · Rust edition of [Knotter by Mattia Basaglia](https://gitlab.com/mattbas/Knotter)

Draw Celtic knots by editing a graph. Each edge creates a crossing, and the strands follow the connections around each node. Change the graph to reshape the weave, then save an editable `.knot` project or export artwork as SVG or PNG.

[Knotter RS 0.2.0](https://github.com/lobodapaul/knotter-rs/releases/tag/v0.2.0) is a preview release. Please use **Save as** on copies of important older projects.

![Knotter RS in dark mode with the grid controls at the top right](docs/dark.png)

## Installation

See [releases](https://github.com/lobodapaul/knotter-rs/releases) for available packages. The source includes examples, tests and the packaging scripts. The graphical editor needs a desktop session with a working OpenGL driver.

- **Windows 10 or 11, x64** — Run `Knotter-RS-0.2.0-Setup-x64.exe`. This unsigned per-user installer adds a Start menu shortcut, an Open With entry for `.knot` files and an uninstaller in Windows Settings. Check the published SHA-256 hash before installing.
- **Debian 12 or 13, amd64** — Open a terminal in the download directory and run the following command.

```sh
sudo apt install ./knotter-rs_0.2.0-1_amd64.deb
```

Open **Knotter RS** from the application menu or run `knotter-rs`. To remove it, run `sudo apt remove knotter-rs`.

## Make your first design

1. Choose **+ Pattern** to preview a lattice, ring, star, spiral or knotted text. A ring with one layer makes a polygon. **Replace design** keeps an undo step. **Insert into design** places selected nodes at the center of the current view and uses the current knot style.
2. For a blank project, choose **New**. With **Draw**, click to create a chain. Click an existing node to connect to it. Right-click or press **Esc** to end the chain.
3. With **Select**, drag a node to change the design. Double-click a graph edge to split it. Drag a single node onto another to join them. Shift-click or drag a box to select several nodes, then rotate, flip, resize or duplicate the group.
4. Choose **Crossing** and click an edge to cycle through regular, inverted, wall and hole. A wall runs two strands along the edge. A hole turns them back. Select an edge to adjust the crossing gap, position and handle length.
5. Adjust **Knot style**. Colors repeat across separate loops. A single continuous loop uses the first color. Add a border to outline the strands. For clear crossings, try a gap a little wider than the strand plus its borders.
6. Press **P** to preview without the graph. Choose **Save as** to keep the editable project. Choose **Export** for scalable vector paths or a transparent or white PNG.

## Grid and appearance

Choose **Dark mode** in the top bar. If the knot uses black or dark strands, check **Light canvas** to keep light paper behind it. Choose **Light mode** to switch the whole editor back.

- Press **G** or click **Grid** to show or hide the grid. **S** or **Snap** independently turns snapping on or off.
- At the top of the right panel, pick **Lines** or **Dots**, then choose **Square**, **Triangle** or **Triangle 90°**. Adjust **Contrast** to make the guides softer or stronger.
- Drag **Spacing** or click its number and type a value from 1 to 512 drawing units. When points get too close together, the editor doubles the spacing until they are at least 10 screen points apart. The panel shows the temporary step. Snapping follows the visible grid. Zoom in for finer placement.
- Changing grid appearance shows the grid again. **Reset** in the Grid section restores square lines, spacing 32 and contrast 55%, and turns off snapping.

Knotter RS remembers the theme, canvas and grid controls between sessions. These settings leave project files and exported artwork unchanged.

![Light mode with adjustable grid spacing, contrast and knot style](docs/editor.png)

Drag a PNG or JPEG onto the editor as a temporary tracing guide. Scroll down to **Tracing image** to adjust its opacity, scale and center. The guide is left out of saved projects and exports.

![Pattern generator with a live preview](docs/patterns.png)

## Shortcuts

| Action | Keys |
| --- | --- |
| Select, draw, change crossing, erase, pan | V, D, C, E, H |
| Zoom, pan, fit to canvas | Wheel, Space + drag or middle drag, F |
| Preview, grid, snap | P, G, S |
| New, open, save, save as | Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Shift+S |
| Patterns, export, help | I, Ctrl+E, F1 |
| Undo, redo | Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z |
| Select all, duplicate, delete | Ctrl+A, Ctrl+D, Delete |
| Copy, cut, paste within the app | Ctrl+C, Ctrl+X, Ctrl+V |
| Nudge the selection | Arrow keys, Shift for grid-sized steps |

## Compatibility

The loader reads version 3 and 4 XML and handles the older nested node layout. It writes version 4. All 72 upstream letter projects have been tested through import, save, reopen and SVG generation. The legacy nested layout has a synthetic test. Third-party files and custom plugins may differ.

The editor supports the four built-in edge types, four cusp shapes, local style overrides, multiple stroke colors, borders and solid brushes. This release opens one document per window. It omits the QtScript plugin system, translated UI, custom toolbars and some legacy import and export options. Unknown shape names and unsupported brush patterns produce an error. Older style fields without a version 4 equivalent may be lost on conversion.

The editor checks the generated XML before replacing a project on disk. Limits include 32 MiB per project, 50,000 nodes, 100,000 edges, and 48 megapixels per PNG. SVG is useful for larger artwork. Tracing guides last for the current session.

## Command line

```sh
knotter-rs -b examples/ring.knot -o ring.svg --scale 3 -o ring.png
knotter-rs -b --pattern star -o star.knot --white -o star.png
knotter-rs -b examples/classic.knot --graph -o construction.svg
knotter-rs --bench 50 30
```

Use `-b` for batch work without a desktop. Each `-o` exports the most recently loaded graph. PNG scale defaults to 2. On Windows the executable is a GUI application. Launch it from a process that waits for completion when scripting exports.

## Performance and verification

The Rust engine sorts edges around each node, pairs their handles, then walks each strand in order. The editor caches the rendered knot until the design or view changes. The [benchmark notes](benchmark/README.md) and [measurements](benchmark/measurements.csv) cover geometry generation only.

The release tests exercise file compatibility, PNG transparency, SVG structure, invalid input, Unicode filenames, editing gestures, grid snapping and rendering against a reference produced by the C++ graph engine. The interface images above are generated from the actual egui layout using a test-only software renderer. Live Windows installation and live desktop interaction have not been verified for this preview.

## Build from source

Use stable Rust with Cargo. These packages were built with Rust 1.91.1. On Debian, install `build-essential`, `pkg-config`, `binutils` and `dpkg-dev`. Cargo fetches the dependencies pinned in `Cargo.lock` on the first build.

```sh
cargo build --release --locked
cargo test --release --locked
cargo run --release --locked -- examples/ring.knot
./packaging/build-deb.sh
```

For a Windows build from Debian, install the GNU MinGW-w64 x86-64 toolchain including windres, and NSIS 3.11 with its 64-bit Unicode target.

```sh
rustup target add x86_64-pc-windows-gnu
./packaging/build-windows.sh
```

Packages are written to `dist/`. For compatibility with Debian 12, build on Debian 12 or link against its libc and libm. The Debian script reads the required glibc version from the resulting binary. Both installer builds include the guide and license notices.

## License and credits

Knotter RS 0.2.0, modified December 12, 2026. Distributed under the GNU General Public License, version 3 or any later version, without warranty. See [COPYING](COPYING).

The Rust geometry and XML implementations adapt the original Knotter design, copyright 2012–2020 Mattia Basaglia. The 72 letter graphs come from [upstream revision fb8f145](https://gitlab.com/mattbas/Knotter/-/tree/fb8f1457c42d40df523860bb1cda55eca609f3b9). The new four-loop coral and raspberry logo was created for Knotter RS from reference artwork supplied by Paul Loboda. The application, interface, rendering backend, tests and installers were rebuilt for this edition. See [AUTHORS](AUTHORS) for credits and [THIRD-PARTY.txt](THIRD-PARTY.txt) for dependency and font notices. Third-party components retain their own licenses.
