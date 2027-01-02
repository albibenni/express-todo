# Express Todo

An on-demand Todoist quick-add dialog for Linux/Hyprland and macOS/AeroSpace, written in Rust with a [Slint](https://slint.dev/) interface.

![Express Todo sample dialog](docs/dialog.png)

Select text, press the shortcut, adjust the task, and press Enter. Press the shortcut again, press Escape, or click outside to close. The application exits when dismissed; it does not install a daemon or background hotkey service. In-flight credential/task operations finish safely before exit. The first launch requires connecting your Todoist account.

Features:

- Task title, description, P1–P4 priority, projects, and multiple labels.
- Today/tomorrow/next-week presets and natural-language schedules, including times and recurrence.
- Title date shortcuts (`2d`, `1w`, `1m`), `#project` suggestions, and a keyboard-operable calendar picker.
- Check matching **active** tasks and open them in Todoist. Matching is a case-insensitive literal substring of the task title; completed tasks are excluded. It does not delete tasks or automatically prevent adding a duplicate.
- Browser-based OAuth with PKCE S256 and credentials stored in Secret Service on Linux or Keychain on macOS.
- Single-instance toggle and a responsive interface while network/keyring work runs on a worker thread.
- Safe demo mode with no selection capture, keyring access, or Todoist calls.
- Persistent field labels, keyboard-operable controls, native accessibility integration, and a contrast-checked dark palette. Account options are in the header; the disconnected view offers a prominent Connect action.

See [UI and accessibility guidelines](docs/UI.md) for palette, interaction, and validation rules. [Disconnected preview](docs/disconnected.png).

## Build and install

Use Rust **1.97.1** with `rustfmt` and `clippy` (the dependency minimum is Rust 1.95). Cargo.lock is committed for reproducible dependency resolution.

On Arch/Omarchy, the build needs a compiler, `pkgconf`, D-Bus development files, fontconfig/freetype, libxkbcommon, and Wayland/X11 libraries. For selection capture, install `wl-clipboard`. On Ubuntu:

```bash
sudo apt-get install build-essential pkg-config libdbus-1-dev \
  libfontconfig1-dev libfreetype6-dev libxkbcommon-dev libwayland-dev \
  libx11-dev libxcb1-dev fonts-dejavu-core wl-clipboard lua5.4
```

On macOS, install the Xcode Command Line Tools (`xcode-select --install`) and Rust. The native Keychain and Accessibility frameworks are used directly; Homebrew Python, Node, Qt, and Quickshell are not required.

```bash
rustup toolchain install 1.97.1 --profile minimal --component rustfmt --component clippy
rustup override set 1.97.1
./scripts/setup-hooks
./scripts/check
./scripts/install
```

The installer builds an optimized binary at `~/.local/bin/express-todo`. On Linux it also installs a desktop launcher. It does not edit window-manager bindings automatically. A running Linux Secret Service provider, such as GNOME Keyring or KeePassXC's Secret Service integration, is required for authentication; credentials are never written to a plaintext fallback file.

## Hyprland / Omarchy

Check existing bindings before adding **Super+Alt+T**. The Omarchy Lua example is [packaging/hyprland.lua](packaging/hyprland.lua). Put its binding in your personal bindings file and its window rule in your personal windows file. The binding's description automatically appears in **Super+K**.

```lua
o.bind("SUPER + ALT + T", "Todoist quick add (toggle)",
    (os.getenv("HOME") or "") .. "/.local/bin/express-todo")
o.window("io.albibenni.ExpressTodo", { float = true, center = true })
dofile((os.getenv("HOME") or "") .. "/.config/express-todo/hyprland-dismiss.lua")
```

The installer copies the dismissal helper to that config path. Its non-consuming mouse bindings dismiss an existing dialog only after an outside click; normal clicks still reach other apps. This avoids closing on mere pointer movement with Hyprland's focus-follows-mouse setting. No helper process starts when the dialog is absent. Other desktops, including macOS, use native window deactivation for dismissal. Browser OAuth temporarily suspends auto-dismissal so the consent flow can finish.

Validate with `hyprctl reload` and `hyprctl configerrors`. For traditional Hyprland configurations, use `bind = SUPER ALT, T, exec, ~/.local/bin/express-todo` and the window-rule syntax supported by your installed Hyprland version.

## macOS / AeroSpace

Merge [packaging/aerospace.toml](packaging/aerospace.toml) into your existing `~/.aerospace.toml`; do not replace the file or duplicate existing TOML sections. Check whether **Cmd+Alt+T** is already assigned.

```toml
[mode.main.binding]
cmd-alt-t = 'exec-and-forget "$HOME/.local/bin/express-todo"'

[[on-window-detected]]
if.window-title-regex-substring = '^Express Todo$'
run = 'layout floating'
```

Reload AeroSpace with `aerospace reload-config`. Selected text is read from the previously focused application's `AXSelectedText` Accessibility attribute before the dialog takes focus. Grant Express Todo access under **System Settings → Privacy & Security → Accessibility**. If the calling terminal/AeroSpace is the identity macOS lists, grant the listed launcher access as appropriate. Rebuilding/moving an unsigned binary can require reauthorizing it. Some apps do not expose selected text; those open an empty title.

The macOS release archives contain command-line executables, not notarized `.app` bundles. Build locally for personal use or sign/package them through your own Apple distribution process. Actual macOS selection and Keychain behavior still need testing on a Mac; CI compiles and tests the platform code on both Apple Silicon and Intel.

## Selection behavior

- Linux reads only Wayland's **PRIMARY** selection using a bounded `wl-paste` request. Apps that do not publish PRIMARY open an empty title. PRIMARY can remain populated after a visual selection is cleared; Wayland does not provide a universal way to distinguish that stale selection from a current highlight.
- macOS reads the Accessibility selected-text attribute. Without permission, a supported text element, or selected text, the title is empty.
- Neither platform reads the regular clipboard or synthesizes Copy. Use `express-todo --blank` to explicitly skip capture.

No active-page URL or Obsidian note link is inferred. Paste a link into the description when needed.

## Quick scheduling and projects

Type a trailing date shortcut in the title: `Review notes 2d` schedules two days from your computer's local date and submits the title `Review notes`. Use positive whole numbers with `d` (days), `w` (seven-day weeks), or `m` (calendar months), in either case. Month additions clamp to the last valid day: January 31 + `1m` becomes February 28, or February 29 in a leap year. Invalid shortcuts stay literal title text. Only the final token is recognized.

The shortcut's date appears immediately in Schedule and in a preview below the title. Deleting the shortcut restores the previous schedule. Editing Schedule, choosing a preset, or selecting/clearing a calendar date overrides it; deleting the shortcut then keeps that explicit choice. Changing the shortcut applies a new date. An unchanged shortcut stays pinned across midnight and submission retries.

Type `#` at the start of a title word to choose a project, including Inbox. Suggestions use case-insensitive substring matching in the existing project order. Keep typing to filter; use ↑/↓ and Enter or click a suggestion to select it. Selection removes the hashtag token, updates Project, and keeps title editing active. Enter selects the suggestion before it can submit the task. Escape closes suggestions and preserves the text; unmatched or unaccepted hashtags remain literal title text.

Click **Choose date** beside Schedule for a Monday-first calendar. Use arrows to move by day/week, Page Up/Down or the header buttons to change month, and Enter/Space to select a day. Today schedules the local date; Clear date removes the schedule. Escape or Close leaves the schedule unchanged. A selected day replaces the entire schedule, including any time or recurrence text. The calendar adds no recurrence controls.

Duplicate checking uses the same cleaned title as task creation. A title containing only a date shortcut cannot be submitted.

## Connect Todoist

Click **Connect Todoist**. Express Todo registers a public OAuth client using Todoist's dynamic registration endpoint, requests `data:read_write`, and opens your browser. No client secret, API token, hosted callback page, or changes to the Obsidian plugin are needed.

A temporary HTTP listener binds only to `127.0.0.1:43829` and receives the registered `http://localhost:43829/callback` redirect. It verifies the callback path, Host, HTTP method, single-valued parameters, and OAuth state before exchanging the code with the PKCE verifier. It closes after success, cancellation, or a three-minute timeout. The port is local to your machine; no router forwarding is needed. If occupied, connection fails with a visible message.

The keyring stores the client ID, access token, refresh token, and expiry together. Expiring tokens refresh on demand; a 401 triggers at most one refresh/retry. Rotated credentials are saved before continuing. Requests have connection/total timeouts, do not follow redirects, and do not expose response bodies or tokens in error messages.

**Forget connection** removes local credentials. To revoke access at Todoist as well, use Todoist Settings → Integrations. PKCE and registration follow the [Todoist OAuth documentation](https://developer.todoist.com/api/v1/).

An unchanged task retains its creation request ID for retries during the current dialog. If an add times out, retry without editing, or use **Check if exists**. Closing/reopening starts a new request ID, so check Todoist before resubmitting after an ambiguous failure.

## Development and validation

Run `make` or `make help` to list the development commands. Common workflows:

```bash
make demo       # sample data; no account access
make check      # formatting, Clippy, and all Rust/Linux Lua checks
make release    # optimized binary in target/release
make install    # build release and update ~/.local/bin/express-todo
```

Other targets include `build`, `test`, `lint`, `fmt`, `fmt-check`, `run`, `blank`, `smoke`, `screenshot`, `screenshot-disconnected`, `hooks`, and `clean`. The existing scripts remain available directly.

```bash
cargo run --locked -- --demo        # sample projects/labels, no real account
cargo run --locked -- --blank       # real account, empty title
cargo run --locked -- --smoke-test  # briefly render sample UI, then exit
./scripts/check                    # formatting + Clippy + tests
cargo run --locked --example screenshot -- docs/dialog.png
```

Tests cover task validation/serialization, PKCE callback validation, pagination, literal matching, token refresh/retry, selection deadlines, single-instance/dismissal socket behavior, focus-loss/OAuth policy, header alignment, headless keyboard/accessibility actions, persistent field names, popover dismissal, small-window action visibility, live status semantics, and palette contrast. Linux checks also run the Lua click-hook fixtures. Test transports and keyrings are isolated fixtures; tests never authorize an account or create a live task.

Some tests bind temporary localhost/Unix sockets. Run them in an environment permitting local sockets; restricted sandboxes may reject them. UI tests use Slint's headless testing backend, and Linux CI also renders the demo under Xvfb with the actual software renderer.

No account data or credentials belong in fixtures, screenshots, environment files, or Git. See [DESIGN.md](DESIGN.md) for boundaries, decisions, and remaining platform checks.

## Git hooks and CI/CD

Run `./scripts/setup-hooks` once per clone. Git does not automatically activate versioned hooks when cloning.

- **pre-commit:** `cargo fmt --check` and staged whitespace validation. It does not rewrite files or stash your work.
- **pre-push:** `./scripts/check`, including all tests and Clippy with warnings denied.
- **CI:** pushes to `main` and pull requests run the same checks on Ubuntu, Apple Silicon macOS, and Intel macOS.
- **Release:** a pushed `vX.Y.Z` tag, matching Cargo.toml, must pass CI before optimized binaries and SHA-256 checksums are published as a GitHub Release. Release artifacts include integration examples and docs. Only the publishing job has repository-write permission.
- **Dependabot:** monthly Rust and GitHub Actions updates, with the Slint crates grouped together.

To release after configuring/pushing a GitHub remote, update the package version and lockfile, commit, tag (for example `git tag v0.1.0`), and push the tag. Local setup does not create a remote, push commits, publish a release, or upload credentials. Protect `main` and require CI in your repository settings if desired.

The application source is MIT licensed. Its UI is made with Slint, which has its own [licensing options](https://slint.dev/license); dependencies retain their respective licenses.
