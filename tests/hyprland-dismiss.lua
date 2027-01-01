local windows, cursor, bindings, dispatched = {}, { x = 0, y = 0 }, {}, 0
hl = {
    get_windows = function(filter)
        assert(filter.class == "io.albibenni.ExpressTodo" and filter.mapped,
            "Hyprland class filters use exact names, not regular expressions")
        return windows
    end,
    get_cursor_pos = function() return cursor end,
    bind = function(key, callback, options)
        assert(options.non_consuming and options.ignore_mods)
        bindings[key] = callback
    end,
    dsp = { exec_cmd = function(command) assert(command:match(" %-%-dismiss$")); return command end },
    dispatch = function() dispatched = dispatched + 1 end,
}
local dismiss = dofile("packaging/hyprland-dismiss.lua")
assert(bindings["mouse:272"] and bindings["mouse:273"] and bindings["mouse:274"])
dismiss()
assert(dispatched == 0, "clicking with no dialog must not start any process")
windows = { { visible = true, hidden = false, at = { x = 100, y = 100 }, size = { x = 400, y = 300 } } }
cursor = { x = 150, y = 120 }
dismiss()
assert(dispatched == 0, "inside clicks must preserve the dialog and its popovers")
cursor = { x = 97, y = 150 }
dismiss()
assert(dispatched == 0, "resize border clicks must not dismiss")
cursor = { x = 600, y = 500 }
bindings["mouse:272"]()
assert(dispatched == 1, "outside clicks must request dismissal")
windows[1].visible = false
cursor = { x = 150, y = 120 }
dismiss()
assert(dispatched == 2, "invisible windows must not count as inside clicks")
print("Hyprland outside-click checks passed")
