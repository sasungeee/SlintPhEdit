if not slintphedit_dialog_windows then
    slintphedit_dialog_windows = hl.window_rule({
        name = "slintphedit-dialog-windows",
        match = {
            class = "^(slintphedit-color|zenity|xdg-desktop-portal-gtk)$",
            title = "^SlintPhEdit — (Color|Open|Save|Discard changes)$",
        },
        float = true,
        center = true,
    })
end

