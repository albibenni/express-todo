-- Omarchy Lua config. The description appears in the Super+K keybinding menu.
o.bind("SUPER + ALT + T", "Todoist quick add (toggle)",
    (os.getenv("HOME") or "") .. "/.local/bin/express-todo")
o.window("io.albibenni.ExpressTodo", { float = true, center = true })
dofile((os.getenv("HOME") or "") .. "/.config/express-todo/hyprland-dismiss.lua")
