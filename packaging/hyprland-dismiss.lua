-- Hidden, non-consuming click observers. No polling, blocking I/O or extra daemon.
local binary = (os.getenv("HOME") or "") .. "/.local/bin/express-todo"
local dismiss_command = "'" .. binary:gsub("'", "'\\''") .. "' --dismiss"
local function dismiss_outside()
    local windows = hl.get_windows({ class = "io.albibenni.ExpressTodo", mapped = true })
    if #windows == 0 then
        return
    end
    local cursor = hl.get_cursor_pos()
    if not cursor then
        return
    end
    for _, window in ipairs(windows) do
        -- Include the resize border. Popovers are rendered within the app window.
        if
            window.visible
            and not window.hidden
            and cursor.x >= window.at.x - 8
            and cursor.x <= window.at.x + window.size.x + 8
            and cursor.y >= window.at.y - 8
            and cursor.y <= window.at.y + window.size.y + 8
        then
            return
        end
    end
    hl.dispatch(hl.dsp.exec_cmd(dismiss_command))
end
for _, button in ipairs({ "mouse:272", "mouse:273", "mouse:274" }) do
    hl.bind(button, dismiss_outside, { non_consuming = true, ignore_mods = true })
end
return dismiss_outside
