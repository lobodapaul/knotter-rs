# <img src="assets/knotter-64.png" width="44" alt=""> Knotter RS

**Created by Paul Loboda** · Rust edition of [Knotter by Mattia Basaglia](https://gitlab.com/mattbas/Knotter)

Draw Celtic knots by editing a graph. Each edge creates a crossing, and the strands follow the connections around each node. Change the graph to reshape the weave, then save an editable `.knot` project or export artwork as SVG, EPS or PNG.

[Knotter RS 0.3.0](https://github.com/lobodapaul/knotter-rs/releases/tag/v0.3.0) is a preview release. Please use **Save as** on copies of important older projects.

![Icon menus, the selection toolbar and a fourfold knot in Knotter RS](docs/plugins.png)

Version 0.3.0 fixes the expanding Save window and introduces icon menus, mirror drawing, editable polygons, selection tools, SVG outlines and EPS export. **File → Fourfold example** opens the [included pattern](examples/fourfold.knot) in Mirror mode.

## Installation

See [releases](https://github.com/lobodapaul/knotter-rs/releases) for available packages. The source includes examples, tests and the packaging scripts. The graphical editor needs a desktop session with a working OpenGL driver.

- **Windows 10 or 11, x64** — Run `Knotter-RS-0.3.0-Setup-x64.exe`. This unsigned per-user installer adds a Start menu shortcut, an Open With entry for `.knot` files and an uninstaller in Windows Settings. Check the published SHA-256 hash before installing.
- **Debian 12 or 13, amd64** — Open a terminal in the download directory and run the following command.

```sh
sudo apt install ./knotter-rs_0.3.0-1_amd64.deb
```

Open **Knotter RS** from the application menu or run `knotter-rs`. To remove it, run `sudo apt remove knotter-rs`.

### Arch Linux, CachyOS and Manjaro (x86-64)

Download the [pacman package](https://github.com/lobodapaul/knotter-rs/releases/download/v0.3.0/knotter-rs-0.3.0-1-x86_64.pkg.tar.zst) and [Arch checksums](https://github.com/lobodapaul/knotter-rs/releases/download/v0.3.0/Knotter-RS-0.3.0-Arch.sha256) to the same directory. The prebuilt package is unsigned and needs glibc 2.43 or newer. Run these commands from that directory.

```sh
sha256sum --check --ignore-missing Knotter-RS-0.3.0-Arch.sha256 &&
    sudo pacman -U ./knotter-rs-0.3.0-1-x86_64.pkg.tar.zst
```

Launch **Knotter RS** from the application menu or run `knotter-rs`. Open an example from `/usr/share/doc/knotter-rs/examples/`. To uninstall, run `sudo pacman -R knotter-rs`.

#### Build locally with makepkg

The [AUR build files](packaging/aur) are hosted here on GitHub. The [source package](https://github.com/lobodapaul/knotter-rs/releases/download/v0.3.0/knotter-rs-0.3.0-1.src.tar.gz) contains the same PKGBUILD and .SRCINFO. To compile against your own system libraries, install `base-devel` and `git`, then run the following as a regular user.

```sh
git clone https://github.com/lobodapaul/knotter-rs.git
cd knotter-rs/packaging/aur
less PKGBUILD
makepkg -si
```

The recipe checks the release source archive against its SHA-256 hash, fetches the Rust dependencies pinned in `Cargo.lock`, runs the test suite and checks three export formats. For a new release, update the version and checksum in `PKGBUILD` and regenerate the metadata with `makepkg --printsrcinfo > .SRCINFO`.

## Make your first design

1. Choose **+ Pattern** to preview a lattice, ring, polygon, star, spiral or knotted text. **Plugins → Insert → Insert Polygon** lets you set the number of sides and add a center node with spokes. **Replace design** keeps an undo step. **Insert into design** places selected nodes at the center of the current view and uses the current knot style.
2. For a blank project, choose **File → New**. With **Tools → Edge Chain**, click to create a chain. Click an existing node to connect to it. Right-click or press **Esc** to end the chain.
3. With **Select**, drag a node to change the design. Double-click a graph edge to split it. Drag a single node onto another to join them. Shift-click or drag a box to select several nodes, then rotate, flip, resize or duplicate the group.
4. Choose **Crossing** and click an edge to cycle through regular, inverted, wall and hole. A wall runs two strands along the edge. A hole turns them back. Select an edge to adjust the crossing gap, position and handle length.
5. Adjust **Knot style**. Colors repeat across separate loops. A single continuous loop uses the first color. Add a border to outline the strands. For clear crossings, try a gap a little wider than the strand plus its borders.
6. Press **P** to preview without the graph. Choose **Save as** to keep the editable project. Choose **Export** for scalable vector paths or a transparent or white PNG.

## Draw a mirrored knot

Choose **Tools → Mirror** or press **M**. The pink lines mark the mirrors. **Set center** uses your next click to place the pivot. **View center** returns it to the middle of the visible canvas. Pan and zoom leave the pivot attached to your drawing.

- **Reflect** uses 1 to 64 mirror axes, with four selected initially. A point between guides creates a pair per axis. A point on a guide merges with its reflection. Reflected crossings reverse their handedness.
- **Rotate** repeats the original around the pivot 2 to 64 times. Choose this for exactly three, five or any other number of equally spaced copies without reflection.
- **Join starts** connects neighboring starting points. Turn it off to start separate motifs. Endpoints that meet share one node either way.
- Click to extend all copies together. Right-click or press **Esc** to finish. One Undo reverses one click for the entire set. After drawing, edit the resulting nodes and edges individually with **Select**.

To reproduce the fourfold example, start a blank project with a square grid of 32 and enable **Snap**. Use four mirrors at 0° with **Join starts** enabled. From the pivot, click four squares up. Go two squares right, two down, two left and two up, clicking at each turn. Press **Esc** and then **P**. The sample uses pointed cusps, a red strand of width 10, no border and a crossing gap of 16.

![The Mirror toolbar and symmetry guides](docs/mirror.png)

## Menus and editing tools

Hover over a toolbar icon to see its command. **View → Toolbars** toggles each group. You can save your layout in **Edit → Preferences**.

| Menu | What you can do |
| --- | --- |
| Nodes | Connect every selected pair, disconnect selected pairs, merge at their average position, erase, extend the selection to linked nodes, flip, rotate or scale. |
| Tools | Select, draw an edge chain, toggle links, mirror a chain, edit crossings, pan, erase or recalculate paths. Toggle Edges supports dragging between nodes or clicking an edge or gap. |
| View → Dialogs | Open controls for selected edges, selected nodes, appearance, borders, default style, background and grid. Jump between edits in Action History or run drawing commands in Script Console. |
| Plugins → Other | Create concentric frames, fill an area with a lattice, mirror an existing selection around the document origin, randomize selected positions or merge duplicates by radius. |
| Plugins → Insert | Generate a lattice, polygon, spiral, star, ring or text with a preview. |
| Plugins → External | Send an SVG copy to Inkscape, a PNG copy to GIMP or a copy to another installed program. Choose executable paths and enabled groups in Configure Plugins. Save external edits separately. |

Select multiple nodes to reveal corner handles. Choose **Nodes → Rotate** or **Scale** for a numeric value or drag a corner. Hold Shift to snap turns to 15° or scale proportionally. The checkboxes for **Curve**, **Angle**, **Distance** and **Shape** override the default independently. Clear a checkbox to inherit that property again.

The Script Console accepts one Knotter RS command per line. It numbers nodes from 1. For example, this block selects the drawing, turns it 45° and shrinks it to 90% in a single undo step.

```text
all
rotate 45
scale 90
```

## Export artwork

Choose **File → Export** or press **Ctrl+E**.

- **Save SVG** keeps editable strokes. Tick **SVG stroke to path** before saving to expand all strands, borders and optional graph lines into filled vector paths. The default name adds `-outlined`. Overlapping colors remain separate layers.
- **Save EPS** produces vector outlines with a bounding box. EPS has no alpha channel. Translucent colors are blended against white.
- **Save PNG** supports a transparent or white background, a size multiplier and antialiasing.

![Export window with SVG stroke to path selected](docs/export.png)

## Grid and appearance

Choose **Dark mode** in the top bar. If the knot uses black or dark strands, check **Light canvas** to keep light paper behind it. Choose **Light mode** to switch the whole editor back.

- Press **G** or click **Grid** to show or hide the grid. **S** or **Snap** independently turns snapping on or off.
- At the top of the right panel, pick **Lines** or **Dots**, then choose **Square**, **Triangle** or **Triangle 90°**. Adjust **Contrast** to make the guides softer or stronger.
- Drag **Spacing** or click its number and type a value from 1 to 512 drawing units. When points get too close together, the editor doubles the spacing until they are at least 10 screen points apart. The panel shows the temporary step. Snapping follows the visible grid. Zoom in for finer placement.
- Changing grid appearance shows the grid again. **Reset** in the Grid section restores square lines, spacing 32 and contrast 55%, and turns off snapping.

Knotter RS remembers the theme, canvas and grid controls between sessions. These settings leave project files and exported artwork unchanged.

![Dark mode with adjustable grid spacing, contrast and knot style](docs/dark.png)

Drag a PNG or JPEG onto the editor as a temporary tracing guide. Scroll down to **Tracing image** to adjust its opacity, scale and center. The guide is left out of saved projects and exports.

[Light mode](docs/editor.png) · [Pattern preview](docs/patterns.png) · [View dialogs](docs/view_menu.png)

## Shortcuts

| Action | Keys |
| --- | --- |
| Select, edge chain, toggle edges, mirror, change crossing, erase, pan | V, D, T, M, C, E, H |
| Original selection and chain shortcuts | Alt+Shift+E, Alt+Shift+L |
| Connect, merge, select connected | F with two or more nodes, Ctrl+M, Ctrl+L |
| Refresh path, reset view, actual size | F5, 0, 1 |
| Zoom, pan, fit to canvas | Wheel, Space + drag or middle drag, Home or F with fewer than two nodes |
| Preview, grid, snap | P, G, S |
| New, open, save, save as | Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Shift+S |
| Patterns, export, help | I, Ctrl+E, F1 |
| Undo, redo | Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z |
| Select all, duplicate, delete | Ctrl+A, Ctrl+D, Delete |
| Copy, cut, paste within the app | Ctrl+C, Ctrl+X, Ctrl+V |
| Nudge the selection | Arrow keys, Shift for grid-sized steps |

## Compatibility

The loader reads version 3 and 4 XML and handles the older nested node layout. It writes version 4. All 72 upstream letter projects have been tested through import, save, reopen and SVG generation. The legacy nested layout has a synthetic test. Third-party files and custom plugins may differ.

The editor supports the four built-in edge types, four cusp shapes, local style overrides, multiple stroke colors, borders and solid brushes. This release opens one document per window. Bundled tools run as native Rust operations. Third-party QtScript programs, translated menus, custom toolbar arrangements and some legacy import and export options remain unsupported. Unknown shape names and unsupported brush patterns produce an error. Older style fields without a version 4 equivalent may be lost on conversion.

The editor checks the generated XML before replacing a project on disk. Limits include 32 MiB per project, 50,000 nodes, 100,000 edges, and 48 megapixels per PNG. SVG is useful for larger artwork. Tracing guides last for the current session.

## Command line

```sh
knotter-rs -b examples/ring.knot -o ring.svg --scale 3 -o ring.png
knotter-rs -b --pattern star -o star.knot --white -o star.png
knotter-rs -b examples/classic.knot --graph -o construction.svg
knotter-rs -b examples/fourfold.knot --stroke-to-path -o outlines.svg -o knot.eps
knotter-rs -b --pattern polygon -o polygon.knot
knotter-rs --bench 50 30
```

Use `-b` for batch work without a desktop. Each `-o` exports the most recently loaded graph. Use `--strokes` to switch back to editable SVG strokes. PNG scale defaults to 2. On Windows the executable is a GUI application. Launch it from a process that waits for completion when scripting exports.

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

## Ubuntu Snap packaging

Run `snapcraft` at the repository root on an amd64 build host. The [Snapcraft recipe](snap/snapcraft.yaml) verifies the SHA-256 checksum of the published Debian package before extracting the editor. For each release, update the version, release URLs and checksum together. The Snap uses strict confinement and the GNOME 42 runtime. To use another graphics editor, export your artwork and open the file in that application.

## Privacy

The editor works offline and saves files on your device. The [privacy policy](PRIVACY.md) explains how it handles projects, settings, temporary exports and links to GitHub.

## License and credits

Knotter RS 0.3.0, modified December 12, 2026. Distributed under the GNU General Public License, version 3 or any later version, without warranty. See [COPYING](COPYING).

The Rust geometry, XML, selection and bundled editing tools adapt the original Knotter design, copyright 2012–2020 Mattia Basaglia. The 72 letter graphs come from [upstream revision fb8f145](https://gitlab.com/mattbas/Knotter/-/tree/fb8f1457c42d40df523860bb1cda55eca609f3b9). The new four-loop coral and raspberry logo was created for Knotter RS from reference artwork supplied by Paul Loboda. The application, interface, rendering backend, tests and installers were rebuilt for this edition. See [AUTHORS](AUTHORS) for credits and [THIRD-PARTY.txt](THIRD-PARTY.txt) for dependency and font notices. Third-party components retain their own licenses.
