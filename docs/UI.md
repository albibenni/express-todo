# UI and accessibility guidelines

The dialog uses a neutral dark canvas, raised field/account surfaces, and one warm coral accent for primary actions. Keep explicit colors in `ui/theme.slint`; use semantic tokens in layouts and shared controls rather than adding unrelated colors per widget. Slint's standard input widgets retain their own selection and focus treatment, while field frames provide an additional contrasting outline.

## Color and legibility

- Use at least **4.5:1** contrast for normal text and **3:1** for interactive boundaries and focus indicators against adjacent app surfaces. Automated tests evaluate the actual exported theme tokens using WCAG relative luminance.
- Current muted text exceeds **8:1** on the canvas/account surface. Primary-button text exceeds **7:1** across default, hover, and pressed colors. Field boundaries exceed **3:1** against the canvas, surface, and field fill.
- Disabled custom controls remain readable; their primary accent/hover behavior is removed. Connection status explains why account-dependent controls are unavailable.
- Never convey a state with color alone: status uses words; selected date presets use a checkmark plus a checked accessibility state. Priorities include both their number and meaning.
- Preserve readable placeholder and supporting text. Field labels remain visible after users enter text.

These targets follow [WCAG text contrast](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum) and [non-text contrast](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast). Contrast checks are not a claim of full WCAG conformance.

## Controls and semantics

- Every field has a persistent visible label and an accessible name; optional/required behavior is described without relying on placeholder text.
- Keep standard text inputs and combo boxes for native editing, selection, input methods, and keyboard behavior. Custom action buttons must implement pointer, Enter, Space, accessibility activation, disabled state, and visible focus together.
- Standard actions have at least **40px** height. Date presets have **32px** targets with spacing. Labels in the popover have at least **36px** height.
- Status text is a polite live region. Failed requests remain visible rather than disappearing behind the connection prompt.
- Slint's **accessibility** Cargo feature must stay enabled so semantics reach platform accessibility APIs. Element-tree tests alone do not prove that native bridge is present.

## Layout and keyboard

- Use one native window close affordance. Cancel and Escape also dismiss the dialog; there is no duplicate title-bar close button inside the form.
- Keep Account options separate from task submission. When disconnected, show a clear Connect action near the connection explanation.
- Initial focus goes to the task title. Enter in that field submits only when ready; Space/Enter activate focused action buttons. Tab follows the form's reading order.
- Escape dismisses an open popover first, preserving the task draft. Popovers expose named actions, including Done/Close.
- Title project suggestions keep focus in the native text input. Up/Down changes the highlighted project and scrolls it into view; Enter accepts it without task submission. Escape preserves the literal hashtag text.
- The date-shortcut preview announces the resolved date and any explicit override. Calendar weeks begin on Monday; arrows move the pending date, Page Up/Down changes month, Enter/Space selects, and Escape/Close cancels. Selecting a date replaces the entire schedule.
- The status badge and Account button share a vertical center. A regression test compares their rendered geometry.
- Outside interaction dismisses the window and exits the process. Hyprland uses a non-consuming compositor click hook so pointer movement alone cannot dismiss; other desktops use native focus loss. OAuth's browser handoff is exempt. During an in-flight operation the window hides immediately and exits after credential/task handling finishes.
- The form scrolls at reduced window height, keeping account/status information and submission controls outside the scrolling region. Test the minimum **640 × 500** logical size so primary actions cannot be clipped.
- Avoid continuous animation or polling for styling. Hover and focus redraw in response to input events.

## Validation

`tests/ui.rs` checks palette contrast, persistent field names, native-style keyboard submission/dismissal, custom-button accessibility/pointer/keyboard activation, disabled-state enforcement, popover Escape handling, live status semantics, and visible action targets at minimum size.

Render connected and disconnected sample states with `examples/screenshot.rs`; append `--disconnected` after the output path for the latter. Inspect both at the desktop's normal scale and an increased scale. Screenshots contain only sample app pixels.

The Linux accessibility bridge compiles with the app, and CI builds both Mac architectures. Actual speech output, focus announcements and navigation with Orca/VoiceOver still need interactive validation on the respective OS. The automated semantic checks do not replace that platform testing.
