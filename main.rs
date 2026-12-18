mod config;
mod files;
mod paint;
mod shortcuts;
use image::{Rgba, RgbaImage as Pic};
use paint::{P, Stroke};
use slint::{ComponentHandle, Image, Rgba8Pixel, SharedPixelBuffer};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    process::Command,
    rc::Rc,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
slint::include_modules!();

#[derive(Default)]
struct Frame {
    image: Pic,
    number: usize,
}
#[derive(Default)]
struct Doc {
    frame: Frame,
    undo: Vec<Frame>,
    redo: Vec<Frame>,
    drag: Option<Stroke>,
    preview: Pic,
    dirty: bool,
}
impl Doc {
    fn show(&self, ui: &Editor) {
        let im = if self.drag.is_some() {
            &self.preview
        } else {
            &self.frame.image
        };
        ui.set_iw(im.width() as i32);
        ui.set_ih(im.height() as i32);
        ui.set_photo(Image::from_rgba8(
            SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(im.as_raw(), im.width(), im.height()),
        ));
        ui.set_undoable(!self.undo.is_empty());
        ui.set_redoable(!self.redo.is_empty());
    }
    fn cancel(&mut self, ui: &Editor) {
        if self.drag.take().is_some() {
            self.show(ui);
        }
    }
    fn commit(&mut self, ui: &Editor, number: usize) {
        self.redo.clear();
        self.dirty = true;
        let frame = Frame {
            image: std::mem::take(&mut self.preview),
            number,
        };
        self.undo.push(std::mem::replace(&mut self.frame, frame));
        while self.undo.len() > 1
            && (self.undo.len() > 100
                || self.undo.iter().map(|f| f.image.len()).sum::<usize>() > 256 * 1024 * 1024)
        {
            self.undo.remove(0);
        }
        self.show(ui);
    }
    fn draw(&mut self, ui: &Editor, phase: i32, p: P) -> Result<()> {
        let im = &self.frame.image;
        let b = (
            p.0.clamp(0, im.width() as i32 - 1),
            p.1.clamp(0, im.height() as i32 - 1),
        );
        if phase == 0 {
            if b != p {
                return Ok(());
            }
            let tool = ui.get_tool();
            let c = ui.get_ink();
            self.preview.clone_from(im);
            self.drag = Some(Stroke {
                tool,
                a: b,
                last: b,
                ink: Rgba([c.red(), c.green(), c.blue(), 255]),
                size: ui.get_size(),
                filled: ui.get_filled(),
                text: if tool == 8 {
                    (self.frame.number + 1).to_string()
                } else {
                    ui.get_label().to_string()
                },
            });
        }
        let Some(s) = self.drag.as_mut() else {
            return Ok(());
        };
        if phase == 1 && s.last == b {
            return Ok(());
        }
        let end = phase == 2;
        s.paint(&mut self.preview, im, b, end)?;
        if end {
            let s = self.drag.take().unwrap();
            if s.tool == 11 {
                ui.invoke_fit();
            }
            self.commit(ui, self.frame.number + usize::from(s.tool == 8));
            return Ok(());
        }
        self.show(ui);
        Ok(())
    }
    fn action(&mut self, ui: &Editor, cmd: &str, opts: &files::Options) -> Result<()> {
        if cmd == "c" {
            files::copy(&self.frame.image)?;
            ui.set_message("Copied".into());
            if opts.exit_copy {
                ui.hide()?;
            }
            return Ok(());
        }
        if cmd == "escape" && self.drag.is_some() {
            self.cancel(ui);
            return Ok(());
        }
        self.cancel(ui);
        match cmd {
            "z" | "y" => {
                let (from, to) = if cmd == "z" {
                    (&mut self.undo, &mut self.redo)
                } else {
                    (&mut self.redo, &mut self.undo)
                };
                if let Some(f) = from.pop() {
                    if f.image.dimensions() != self.frame.image.dimensions() {
                        ui.invoke_fit();
                    }
                    to.push(std::mem::replace(&mut self.frame, f));
                    self.dirty = true;
                    self.show(ui);
                }
            }
            "color" => files::color(ui)?,
            "full" => ui.window().set_fullscreen(!ui.window().is_fullscreen()),
            "escape" | "q" => {
                ui.hide()?;
            }
            "o" => {
                if self.dirty
                    && files::dialog(
                        "Discard changes",
                        &[
                            "--question",
                            "--text=Discard changes and open another image?",
                        ],
                    )?
                    .is_none()
                {
                    return Ok(());
                }
                if let Some(name) = files::dialog("Open", &["--file-selection"])? {
                    let image = files::open(Path::new(&name))?;
                    *self = Self {
                        frame: Frame { image, number: 0 },
                        ..Default::default()
                    };
                    ui.set_message(name.into());
                    ui.invoke_fit();
                    self.show(ui);
                }
            }
            "s" | "quick" | "finish" => {
                let path = if cmd == "s" {
                    let suggested = opts
                        .output
                        .clone()
                        .unwrap_or_else(|| config::fresh_path(&opts.directory));
                    let Some(name) = files::dialog(
                        "Save",
                        &[
                            "--file-selection",
                            "--save",
                            &format!("--filename={}", suggested.display()),
                        ],
                    )?
                    else {
                        return Ok(());
                    };
                    PathBuf::from(name)
                } else if let Some(output) = opts.output.as_ref().filter(|_| cmd == "finish") {
                    output.clone()
                } else {
                    std::fs::create_dir_all(&opts.directory)?;
                    config::fresh_path(&opts.directory)
                };
                files::save(&self.frame.image, &path)?;
                ui.set_message(format!("Saved  {}", path.display()).into());
                self.dirty = false;
                if opts.exit_save || cmd == "finish" {
                    ui.hide()?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}
fn main() -> Result<()> {
    let mut opts = files::options()?;
    let config = config::Config::load().unwrap_or_else(|e| {
        eprintln!("Settings: {e}");
        config::Config::default()
    });
    opts.directory = config.directory()?;
    opts.exit_copy |= config.exit_after_copy;
    opts.exit_save |= config.exit_after_save;
    opts.fullscreen |= config.fullscreen;
    let path = match opts.input.take() {
        Some(p) => p,
        None => match files::dialog("Open", &["--file-selection"])? {
            Some(s) => s.into(),
            None => return Ok(()),
        },
    };
    let image = files::open(&path)?;
    slint::BackendSelector::new().select()?;
    slint::set_xdg_app_id("SlintPhEdit")?;
    let ui = Editor::new()?;
    ui.global::<EditorTheme>()
        .set_radius(slintth_runtime::number("Window#SlintPhEdit/radius", 0.));
    if let Err(e) = config.apply(&ui) {
        ui.set_message(format!("Settings: {e}").into());
    }
    shortcuts::install(&ui);
    let fullscreen = opts.fullscreen;
    let doc = Rc::new(RefCell::new(Doc {
        frame: Frame { image, number: 0 },
        ..Default::default()
    }));
    doc.borrow().show(&ui);
    let weak = ui.as_weak();
    let state = doc.clone();
    ui.on_draw(move |phase, x, y| {
        let ui = weak.unwrap();
        let mut doc = state.borrow_mut();
        if let Err(e) = doc.draw(&ui, phase, (x, y)) {
            doc.cancel(&ui);
            ui.set_message(e.to_string().into());
        }
    });
    let weak = ui.as_weak();
    ui.on_action(move |cmd| {
        let ui = weak.unwrap();
        if let Err(e) = doc.borrow_mut().action(&ui, cmd.as_str(), &opts) {
            ui.set_message(e.to_string().into());
        }
    });
    if fullscreen {
        ui.window().set_fullscreen(true);
    }
    ui.show()?;
    if fullscreen {
        // Hyprland may replace the initial fullscreen state during the first configure.
        let weak = ui.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(250), move || {
            if let Some(ui) = weak.upgrade()
                && !ui.window().is_fullscreen()
            {
                ui.window().set_fullscreen(true);
            }
        });
    }
    slint::run_event_loop()?;
    Ok(())
}
#[cfg(test)]
mod tests;
