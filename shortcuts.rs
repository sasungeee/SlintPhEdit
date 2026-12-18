use super::*;
use i_slint_backend_winit::{
    EventResult::{PreventDefault, Propagate},
    WinitWindowAccessor,
    winit::{
        event::WindowEvent,
        keyboard::{KeyCode::*, ModifiersState, PhysicalKey},
    },
};

pub fn install(ui: &Editor) {
    let weak = ui.as_weak();
    let mut mods = ModifiersState::empty();
    ui.window().on_winit_window_event(move |_, event| {
        let Some(ui) = weak.upgrade() else {
            return Propagate;
        };
        match event {
            WindowEvent::ModifiersChanged(m) => mods = m.state(),
            WindowEvent::Focused(false) => mods = ModifiersState::empty(),
            WindowEvent::KeyboardInput { event, .. }
                if event.state.is_pressed() && !mods.alt_key() && !mods.super_key() =>
            {
                let PhysicalKey::Code(code) = event.physical_key else {
                    return Propagate;
                };
                if mods.control_key() {
                    let command = match code {
                        KeyS if mods.shift_key() => "quick",
                        KeyS => "s",
                        KeyO => "o",
                        _ if ui.get_typing() => return Propagate,
                        KeyZ if mods.shift_key() => "y",
                        KeyZ => "z",
                        KeyY => "y",
                        KeyC => "c",
                        _ => return Propagate,
                    };
                    if !event.repeat || matches!(command, "z" | "y") {
                        ui.invoke_action(command.into());
                    }
                    return PreventDefault;
                }
                if !ui.get_typing() {
                    let tool = match code {
                        KeyV => 0,
                        KeyP => 1,
                        KeyH => 2,
                        KeyI => 3,
                        KeyZ => 4,
                        KeyR => 5,
                        KeyE => 6,
                        KeyT => 7,
                        KeyM => 8,
                        KeyU => 9,
                        KeyX => 10,
                        KeyC => 11,
                        _ => return Propagate,
                    };
                    ui.invoke_choose(tool);
                    return PreventDefault;
                }
            }
            _ => {}
        }
        Propagate
    });
}
