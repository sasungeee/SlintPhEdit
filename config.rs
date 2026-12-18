use super::*;
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    tool: Option<String>,
    color: Option<String>,
    size: Option<i32>,
    fill_shapes: bool,
    pub save_directory: Option<PathBuf>,
    pub fullscreen: bool,
    pub exit_after_save: bool,
    pub exit_after_copy: bool,
}
pub const TOOLS: [&str; 12] = [
    "pan",
    "pen",
    "highlighter",
    "line",
    "arrow",
    "rectangle",
    "ellipse",
    "text",
    "number",
    "blur",
    "pixelate",
    "crop",
];
impl Config {
    pub fn load() -> Result<Self> {
        let dir = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or(home()?.join(".config"));
        let path = dir.join("SlintPhEdit/config.toml");
        match std::fs::read_to_string(&path) {
            Ok(s) => Ok(toml::from_str(&s).map_err(|e| format!("{}: {e}", path.display()))?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }
    pub fn apply(&self, ui: &Editor) -> Result<()> {
        let tool = self.tool.as_deref().unwrap_or("pen");
        ui.set_tool(
            TOOLS
                .iter()
                .position(|&t| t == tool)
                .ok_or("Unknown tool")? as i32,
        );
        ui.set_filled(self.fill_shapes);
        if let Some(size) = self.size {
            if !(1..=512).contains(&size) {
                return Err("Size must be between 1 and 512".into());
            }
            ui.set_size(size);
        }
        if let Some(color) = self.color.as_deref().filter(|&s| s != "accent") {
            let hex = color
                .strip_prefix('#')
                .filter(|s| s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit()))
                .ok_or("Expected #RRGGBB or accent")?;
            let rgb = u32::from_str_radix(hex, 16)?;
            ui.set_ink(slint::Color::from_argb_encoded(rgb | 0xff000000));
        }
        Ok(())
    }
    pub fn directory(&self) -> Result<PathBuf> {
        let path = self
            .save_directory
            .as_deref()
            .unwrap_or(Path::new("~/Screenshots"));
        if let Ok(suffix) = path.strip_prefix("~") {
            return Ok(home()?.join(suffix));
        }
        if !path.is_absolute() {
            return Err("Use an absolute save_directory or ~/folder".into());
        }
        Ok(path.to_owned())
    }
}
fn home() -> Result<PathBuf> {
    Ok(std::env::var_os("HOME").ok_or("HOME is unset")?.into())
}
pub fn fresh_path(dir: &Path) -> PathBuf {
    let stamp = chrono::Local::now()
        .format("slintphedit-%Y%m%d-%H%M%S-%3f")
        .to_string();
    let mut path = dir.join(format!("{stamp}.png"));
    let mut i = 1;
    while path.exists() {
        path = dir.join(format!("{stamp}-{i}.png"));
        i += 1;
    }
    path
}
