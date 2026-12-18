use super::*;
use image::{DynamicImage, ImageFormat};
use std::io::{BufWriter, Cursor, Read, Write};
use std::process::Stdio;
#[derive(Default)]
pub struct Options {
    pub directory: PathBuf,
    pub input: Option<PathBuf>,
    pub output: Option<PathBuf>,
    pub fullscreen: bool,
    pub exit_copy: bool,
    pub exit_save: bool,
}
pub fn options() -> Result<Options> {
    let mut o = Options::default();
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("-f" | "--filename") => {
                o.input = Some(args.next().ok_or("Missing filename")?.into())
            }
            Some("-o" | "--output-filename") => {
                o.output = Some(args.next().ok_or("Missing output")?.into())
            }
            Some("--fullscreen") => o.fullscreen = true,
            Some("--early-exit") => o.exit_copy = true,
            Some("--exit-after-save") => o.exit_save = true,
            Some("-h" | "--help") => {
                println!(
                    "slintphedit [--filename|-f] FILE|- [--fullscreen] [--output-filename|-o FILE] [--early-exit] [--exit-after-save]"
                );
                std::process::exit(0);
            }
            Some(s) if s.starts_with('-') && s != "-" => {
                return Err(format!("Unknown option {s}").into());
            }
            _ if o.input.is_none() => o.input = Some(arg.into()),
            _ => return Err("Only one input supported".into()),
        }
    }
    Ok(o)
}
fn prepare_dialogs() {
    // Zenity forwards the title to the portal, which owns the file chooser.
    if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        let _ = Command::new("hyprctl")
            .args(["eval", include_str!("dialogs.lua")])
            .output();
    }
}

pub fn dialog(title: &str, args: &[&str]) -> Result<Option<String>> {
    prepare_dialogs();
    let output = Command::new("zenity")
        .env("LC_ALL", "C.UTF-8")
        .env("LANGUAGE", "en")
        .arg("--modal")
        .arg(format!("--title=SlintPhEdit — {title}"))
        .args(args)
        .output()?;
    match output.status.code() {
        Some(0) => Ok(Some(
            String::from_utf8(output.stdout)?
                .trim_end_matches('\n')
                .into(),
        )),
        Some(1) if output.stderr.is_empty() => Ok(None),
        Some(1) if !String::from_utf8_lossy(&output.stderr).contains("cannot open display") => {
            Ok(None)
        }
        _ => Err(String::from_utf8_lossy(&output.stderr).to_string().into()),
    }
}
fn heif(path: &Path) -> Option<String> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    matches!(ext.as_str(), "avif" | "heif" | "heic").then_some(ext)
}
fn convert(cmd: &mut Command) -> Result<()> {
    let out = cmd.output()?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).to_string().into());
    }
    Ok(())
}
pub fn open(path: &Path) -> Result<Pic> {
    if heif(path).is_some() {
        let dir = tempfile::tempdir()?;
        let png = dir.path().join("decoded.png");
        convert(Command::new("heif-dec").arg(path.canonicalize()?).arg(&png))?;
        return open(&png);
    }
    let img = if path == Path::new("-") {
        let mut data = vec![];
        std::io::stdin().read_to_end(&mut data)?;
        image::load_from_memory(&data)?
    } else {
        let reader = image::ImageReader::open(path)?.with_guessed_format()?;
        let mut decoder = reader.into_decoder()?;
        let orientation = image::ImageDecoder::orientation(&mut decoder)?;
        let mut img = DynamicImage::from_decoder(decoder)?;
        img.apply_orientation(orientation);
        img
    };
    if img.width() == 0 || img.height() == 0 {
        return Err("Empty image".into());
    }
    Ok(img.into_rgba8())
}
pub fn save(im: &Pic, path: &Path) -> Result<()> {
    if let Some(ext) = heif(path) {
        let dir = tempfile::tempdir_in(path.parent().unwrap_or(Path::new(".")))?;
        let png = dir.path().join("frame.png");
        let output = dir.path().join(format!("output.{ext}"));
        im.save(&png)?;
        convert(Command::new("heif-enc").arg("-o").arg(&output).arg(png))?;
        std::fs::rename(output, path)?;
        return Ok(());
    }
    let format = ImageFormat::from_path(path)?;
    let tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
    {
        let mut writer = BufWriter::new(tmp.as_file());
        match format {
            ImageFormat::Jpeg | ImageFormat::Pnm => DynamicImage::ImageRgba8(im.clone())
                .to_rgb8()
                .write_to(&mut writer, format)?,
            _ => im.write_to(&mut writer, format)?,
        }
        writer.flush()?;
    }
    tmp.persist(path)?;
    Ok(())
}
pub fn copy(im: &Pic) -> Result<()> {
    let mut png = Cursor::new(Vec::new());
    im.write_to(&mut png, ImageFormat::Png)?;
    let mut child = Command::new("wl-copy")
        .args(["--type", "image/png"])
        .stdin(Stdio::piped())
        .spawn()?;
    let sent = child.stdin.take().unwrap().write_all(png.get_ref());
    let status = child.wait()?;
    sent?;
    if !status.success() {
        return Err("wl-copy failed".into());
    }
    Ok(())
}
pub fn color(ui: &Editor) -> Result<()> {
    let c = ui.get_ink();
    let initial = format!("#{:02x}{:02x}{:02x}", c.red(), c.green(), c.blue());
    prepare_dialogs();
    // Zenity ignores size requests in the custom color editor. Set the GTK
    // minimum directly, falling back to Zenity's palette without PyGObject.
    let selected = match Command::new("python3")
        .args(["-c", include_str!("color.py"), &initial])
        .output()
    {
        Ok(out) if out.status.success() => {
            if out.stdout.is_empty() {
                return Ok(());
            }
            Some(String::from_utf8(out.stdout)?.trim().to_owned())
        }
        _ => dialog(
            "Color",
            &[
                "--color-selection",
                "--show-palette",
                &format!("--color={initial}"),
            ],
        )?,
    };
    if let Some(s) = selected {
        let rgb = s
            .trim_start_matches("rgba")
            .trim_start_matches("rgb")
            .trim_matches(['(', ')'])
            .split(',')
            .take(3)
            .map(|n| n.trim().parse::<u8>())
            .collect::<std::result::Result<Vec<_>, _>>()?;
        if let [r, g, b] = rgb[..] {
            ui.set_ink(slint::Color::from_rgb_u8(r, g, b));
        } else {
            return Err(s.into());
        }
    }
    Ok(())
}
