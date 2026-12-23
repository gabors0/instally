<p align="center">
  <img src="packaging/io.github.gabors0.Instally.svg" alt="Instally logo" width="96" height="96" />
</p>

<h1 align="center">Instally</h1>

<p align="center">
  <strong>A tactile, macOS DMG-style drag-and-drop installer for Linux AppImages.</strong>
</p>

<p align="center">
  Open any <code>.AppImage</code> from your file manager or drop it onto Instally, pick a destination folder, and drag the app icon into the folder to install it cleanly into your desktop.
</p>

<p align="center">
  <a href="https://flatpark.org/apps/io.github.gabors0.Instally">
    <img src="https://flatpark.org/badges/get-it-on-flatpark.svg" alt="Get it on FlatPark">
  </a>
</p>

<p align="center">
  <img src="docs/screenshots/demo.gif" alt="Instally demo: opening an AppImage from the file manager with Open with Instally, dragging it onto the folder, and installing it" width="736" />
</p>

---

## `.desktop` Entry Customization

Expand the **Entry** drawer to customize the launcher name, comment, freedesktop categories, extra launch arguments, and terminal toggle—or preview the generated `.desktop` file before installing.

<p align="center">
  <img src="docs/screenshots/customize.png" alt="Instally .desktop entry customization panel" width="580" />
</p>

## Features

- **macOS DMG-style drag-to-folder canvas** — Drag the extracted app icon across the stage and drop it onto the destination folder with spring-back physics, hover glow, and click-to-install fallback. Drag the icon out of the window to clear it.
- **"Open With" menu & direct drag-and-drop** — Registers for AppImage MIME types (`application/vnd.appimage`, `application/x-iso9660-appimage`) so you can open any `.AppImage` directly from your file manager or drop files onto the window.
- **Customizable destination folder before dragging** — Switch between presets (`~/Applications`, `~/.local/bin`), pick any directory with the native folder chooser, or type a custom path—and save your preferred default in `~/.config/instally/config.toml`.
- **Customizable `.desktop` entry** — Edit the launcher name, comment, categories, extra launch arguments, and terminal toggle, or inspect the generated `.desktop` file before installing.
- **Safe static AppImage inspection** — Reads Type 2 SquashFS metadata, `.desktop` files, and icons directly in pure Rust (`backhand`) without ever executing untrusted binaries during inspection.
- **Flatpak host integration** — Detects when running inside a Flatpak sandbox and installs `.desktop` launchers and icons straight to the host's `~/.local/share` while launching installed apps on the host.
- **System Light & Dark themes** — Automatically follows your desktop appearance (dark by default).
- **Native Rust UI** — Built with Rust (Edition 2024) and [`anomalyco/rune`](https://github.com/anomalyco/rune).

## Install (Flatpak — Primary)

Flatpak (`io.github.gabors0.Instally`) is the recommended way to install Instally.

### One-line install (`.flatpakref` — Recommended)

Install directly from the GPG-signed GitHub Pages Flatpak repository (also enables automatic updates via `flatpak update`):

```bash
flatpak install --user https://gs0.me/instally.flatpakref
```

Run it from your application menu, via **Open With -> Instally** on any `.AppImage`, or from a terminal:

```bash
flatpak run io.github.gabors0.Instally /path/to/MyApp.AppImage
```

To update or uninstall:

```bash
flatpak update --user io.github.gabors0.Instally
flatpak uninstall --user io.github.gabors0.Instally
```

### From FlatPark

Instally is also available on [FlatPark](https://flatpark.org/apps/io.github.gabors0.Instally). Add the FlatPark remote once, then install:

```bash
flatpak --user remote-add --if-not-exists flatpark https://dl.flatpark.org/flatpark.flatpakrepo
flatpak --user install flatpark io.github.gabors0.Instally
```

Drop `--user` from both commands for a system-wide install.

### From a `.flatpak` bundle

You can also download the single-file `instally.flatpak` bundle from a GitHub Actions workflow artifact and install it locally:

```bash
flatpak install --user instally.flatpak
```

### Build & install locally from source

Fast local build (compiles on the host with your local Rust toolchain and packages into Flatpak without downloading the Rust SDK extension):

```bash
./packaging/flatpak/build-flatpak.sh --local-binary --install
```

Full Flatpak SDK build (compiles inside the Freedesktop Rust SDK):

```bash
./packaging/flatpak/build-flatpak.sh --full-sdk --install
```

You can also export a distributable single-file `.flatpak` bundle with `--bundle dist/instally.flatpak` or inspect the planned steps with `--dry-run`.

### Flatpak sandbox permissions

Because Instally's job is to place AppImages into your chosen folder, create desktop launchers/icons visible to your host desktop environment, and optionally launch the installed app, its Flatpak manifest requests:

- `--filesystem=home` — Read source `.AppImage` files and install them into your chosen destination folder (e.g. `~/Applications` or `~/.local/bin`).
- `--filesystem=xdg-data/applications:create` and `--filesystem=xdg-data/icons:create` — Write `.desktop` entries and extracted icons directly to host `~/.local/share/applications` and `~/.local/share/icons`.
- `--talk-name=org.freedesktop.Flatpak` — Refresh host desktop/icon caches and launch installed AppImages on the host via `flatpak-spawn --host`.

## Install (Native / Source — Secondary)

If you prefer a native user-local installation without Flatpak:

```bash
./packaging/install.sh
```

This builds the release binary (`cargo build --release -p instally-app`), installs `instally` into `~/.local/bin`, and installs the `.desktop` entry, icon, MIME definition, and AppStream metadata under `~/.local/share`.

Use `--prefix <dir>` to customize the prefix, `--binary <path>` to install a pre-built binary, or `--dry-run` to preview changes.

To remove a native installation:

```bash
./packaging/uninstall.sh
```

## Development & Headless Verification

### Run tests and lints

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

### Headless UI snapshots and accessibility tree

Instally ships with deterministic built-in UI scenes (`empty`, `loaded`, `loaded-dark`, `dragging`, `drag-out`, `drop-hover`, `customize`, `installed`) powered by Rune's headless runner (enabled in debug builds and compiled out of stripped release binaries by default), so you can render crisp PNGs or inspect the accessibility tree without a display server:

```bash
# Build debug binary (includes Rune headless tooling)
cargo build -p instally-app

# List available deterministic UI scenes
./target/debug/instally --list-scenes

# Render headless screenshots
./target/debug/instally --scene loaded --snap /tmp/loaded.png
./target/debug/instally --scene dragging --snap /tmp/dragging.png
./target/debug/instally --scene customize --size 580x568 --snap /tmp/customize.png
./target/debug/instally --scene installed --snap /tmp/installed.png

# Export the accessibility tree JSON for a scene
./target/debug/instally --scene loaded --tree /tmp/loaded-tree.json
```

### Packaging validation

```bash
desktop-file-validate packaging/io.github.gabors0.Instally.desktop
appstreamcli validate --no-net packaging/io.github.gabors0.Instally.metainfo.xml
flatpak-builder --show-manifest packaging/flatpak/io.github.gabors0.Instally.yml >/dev/null
flatpak-builder --show-manifest packaging/flatpak/io.github.gabors0.Instally.local.yml >/dev/null
```

## Workspace Layout

- [`crates/instally-core`](crates/instally-core) — Pure Rust static AppImage inspection (ELF/SquashFS), `.desktop` generation, config persistence, installer engine, and Flatpak host integration.
- [`crates/instally-app`](crates/instally-app) — Tactile DMG-style desktop UI built with `rune`.
- [`packaging`](packaging) — Flatpak manifests, build script, `.desktop` file, MIME XML, SVG logo, AppStream metainfo, and native install/uninstall scripts.

## License

MIT — see [LICENSE](LICENSE).
