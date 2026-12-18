# SlintPhEdit

A screenshot editor for Linux and Wayland built with Rust, Slint 1.18.1 and SlintTh.

## Run

```sh
./target/release/slintphedit photo.jpg
./screenshot.sh
grim -g "$(slurp)" - | ./target/release/slintphedit -f - --fullscreen -o shot.png
```

Without a filename, the editor opens a file chooser. The Hyprland script uses Python 3, hyprctl, grim, hyprpicker and slurp. It passes a temporary PPM file to the editor. The editor decides where to save the result.

## Settings

Copy [config.toml](config.toml) to `$XDG_CONFIG_HOME/SlintPhEdit/config.toml` (normally `~/.config/SlintPhEdit/config.toml`). Restart the editor after editing it. The settings control the initial tool, ink, size in pixels, shape fill, quick save directory, fullscreen mode and automatic exit. The ink accepts `"accent"` or a hex value such as `"#FF5252"`. SlintTh reads the interface theme from `$XDG_CONFIG_HOME/SlintTh/config.toml` or `~/.config/SlintTh/config.toml`.

### Window class and theme overrides

The Wayland app ID and Hyprland window class are both `SlintPhEdit`. The canvas and color swatch inherit the global SlintTh radius. To customize the editor only, add this section to `~/.config/SlintTh/config.toml` and restart the editor.

```toml
[instances.SlintPhEdit]
radius = 8
# background = "#2a2c39"
# control-background = "#1e1f29"
# accent-background = "#25a487"
```

The radius is in logical pixels. A value of zero gives square corners. The canvas mask and the 1 px image outline in `control-background` affect only the preview.

## Controls

Hover over an icon for its name and shortcut. Letter shortcuts use physical key positions across keyboard layouts. Click the canvas to return from a text field.

| Shortcut | Action |
| --- | --- |
| Ctrl+S | Always choose a destination |
| Ctrl+Shift+S | Save a new timestamped PNG in the configured directory |
| Enter | Save to the explicit -o path or quick save, then close |
| Ctrl+O, Ctrl+C | Open, copy image |
| Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z | Undo, redo |
| Wheel | Zoom at the pointer |
| Ctrl+wheel | Scroll vertically |
| Shift+wheel | Scroll horizontally |
| Middle drag | Pan |
| Ctrl+plus, Ctrl+minus | Zoom at the center |
| Ctrl+0, Ctrl+1 | Fit, actual size |
| F11, Esc | Toggle fullscreen, cancel a gesture or exit without saving |
| V, P, H | Pan, pen, highlighter |
| I, Z, R, E | Line, arrow, rectangle, ellipse |
| T, M | Text, numbered marker |
| U, X, C | Blur, pixelate, crop |

Select the color swatch to change ink. Use size 1 for single pixels. The bottom bar shows the image dimensions in pixels. Zoom does not affect exported dimensions. For text, type in the field and click the canvas to place the label. Crop applies on release.

The editor supports PNG, JPEG, WebP, BMP, TIFF, GIF, ICO, PPM, TGA and QOI. HEIC, HEIF and AVIF require heif-dec and heif-enc with suitable codecs. Editing uses a single 8-bit RGBA frame. Export discards animation and metadata. Use PNG for transparency and PNG or PPM for stdin.

## Build

Use Rust 1.92+, Slint's winit Wayland dependencies and a prepared [SlintTh](https://github.com/sasungeee/SlintTh) SDK in the adjacent directory. To prepare a fresh SDK, run these commands from the project root.

```sh
git clone https://github.com/sasungeee/SlintTh.git ../SlintTh
(cd ../SlintTh && python3 tools/prepare.py)
```

```sh
cargo build --release --locked
cargo test --locked
cargo test --locked -- --include-ignored
```

The last command includes the optional libheif test. Install zenity for dialogs, wl-copy for the clipboard, and fc-match with a sans font for text and numbers.

The full color editor uses Python 3 with PyGObject and GTK 4. Without them, the editor opens the Zenity palette. On Hyprland with Lua support, SlintPhEdit uses `hyprctl eval` to float and center its own dialogs for the session.

GPL-3.0-only. See LICENSE and NOTICE-SlintTh.
