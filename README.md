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

On Arch/Omarchy, the build needs a compiler, `pkgconf`, D-Bus development files, fontconfig/freetype, libxkbcommon, and Wayland/X11 libraries. For text capture, install `wl-clipboard` on Wayland or `xclip` on X11. On Ubuntu:

```bash
sudo apt-get install build-essential pkg-config libdbus-1-dev \
  libfontconfig1-dev libfreetype6-dev libxkbcommon-dev libxkbcommon-x11-0 libwayland-dev \
  libx11-dev libxcb1-dev fonts-dejavu-core wl-clipboard lua5.4
```

On Apple Silicon Macs running macOS 26 or later, install the Xcode Command Line Tools (`xcode-select --install`) and Rust. The native Keychain and Accessibility frameworks are used directly; Homebrew Python, Node, Qt, and Quickshell are not required.

```bash
rustup toolchain install 1.97.1 --profile minimal --component rustfmt --component clippy
rustup override set 1.97.1
./scripts/setup-hooks
./scripts/check
./scripts/install
```

The installer builds an optimized binary at `~/.local/bin/express-todo`. On Linux it also installs a desktop launcher. It does not edit window-manager bindings automatically. A running Linux Secret Service provider, such as GNOME Keyring or KeePassXC's Secret Service integration, is required for authentication; credentials are never written to a plaintext fallback file.

## Arch Linux / AUR

After the AUR package has been published, install the x86-64 release with an AUR helper, for example `yay -S express-todo-bin`. The package installs `express-todo` in `/usr/bin` and the desktop launcher. A Secret Service provider is required for authentication; install `wl-clipboard` on Wayland or `xclip` on X11 to capture selected text.

For Hyprland, copy `/usr/share/doc/express-todo-bin/hyprland-dismiss.lua` to `~/.config/express-todo/hyprland-dismiss.lua` and change its `binary` variable to `/usr/bin/express-todo`. Use `/usr/bin/express-todo` in the binding below as well.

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

Reload AeroSpace with `aerospace reload-config`. Selected text is read from the previously focused application's `AXSelectedText` Accessibility attribute before the dialog takes focus. Grant Express Todo access under **System Settings → Privacy & Security → Accessibility**. If the calling terminal/AeroSpace is the identity macOS lists, grant the listed launcher access as appropriate. Rebuilding/moving an unsigned binary can require reauthorizing it. When selected text is unavailable, the current clipboard text is used.

Tagged macOS releases include Developer ID-signed, notarized app bundles for Apple Silicon Macs running macOS 26 or later. After the Homebrew tap has been set up and a release published, install with:

```bash
brew install --cask albibenni/tap/express-todo
```

For a Homebrew installation, replace the AeroSpace command above with `exec-and-forget "/Applications/Express Todo.app/Contents/MacOS/express-todo"` (adjust the path if you chose a different app directory). Grant Accessibility permission to the identity macOS lists. Test selection capture, single-instance toggling, and Keychain access on your Mac; their behavior can depend on the launching application and macOS permissions.

## Selection behavior

- Linux reads the **PRIMARY** selection using `wl-paste` on Wayland or `xclip` on X11, then falls back to the regular clipboard if the selection is empty. PRIMARY can remain populated after a visual selection is cleared, so it may contain an earlier selection.
- macOS reads the Accessibility selected-text attribute, then falls back to the current clipboard text if selection is unavailable or empty.
- Neither platform synthesizes Copy. Use `express-todo --blank` to explicitly skip capture.

No active-page URL or Obsidian note link is inferred. Paste a link into the description when needed.

## Quick scheduling and projects

Type a trailing date shortcut in the title: `Review notes 2d` schedules two days from your computer's local date and submits the title `Review notes`. Use positive whole numbers with `d` (days), `w` (seven-day weeks), or `m` (calendar months), in either case. Month additions clamp to the last valid day: January 31 + `1m` becomes February 28, or February 29 in a leap year. Invalid shortcuts stay literal title text. Only the final token is recognized.

The shortcut's date appears immediately in Schedule, and the shortcut is removed from the title. Editing Schedule, choosing a preset, selecting or clearing a calendar date, or typing another shortcut changes the date.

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
make build-release # optimized binary in target/release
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
- **CI:** pushes to `main` and pull requests run the same checks on Ubuntu and macOS 26 on Apple Silicon.
- **Release:** a pushed `vX.Y.Z` tag, matching Cargo.toml, must pass CI before Linux archives and signed, notarized macOS app archives and SHA-256 checksums are published as a GitHub Release. The AUR updater publishes `express-todo-bin`, and the tap updater updates `Casks/express-todo.rb` in the repository owner’s `homebrew-tap` repository. The publishing job has repository-write permission; the tap updater uses a separately scoped token.
- **Dependabot:** monthly Rust and GitHub Actions updates, with the Slint crates grouped together.

Before releasing, create `albibenni/homebrew-tap` and add these Actions repository secrets: `MACOS_CERTIFICATE` (base64-encoded Developer ID Application .p12 with its private key), `MACOS_CERTIFICATE_PASSWORD`, `APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_SPECIFIC_PASSWORD`, and `HOMEBREW_TAP_TOKEN` (a token with Contents read/write access to the tap). Release secrets should only be available to trusted tag-triggered workflows. The tap must be in the same GitHub account or organization as this repository.

For AUR releases, register an AUR account and add a dedicated SSH public key to it. Ensure the account can publish `express-todo-bin` (the first push creates it if the name is available), and add the matching private key as the Actions secret `AUR_SSH_PRIVATE_KEY`. The updater generates `.SRCINFO` with Arch's `makepkg` and pushes the package after the GitHub release. If the name is already owned by someone else, that account must grant co-maintainer access before publishing.

Run `make release TYPE=patch`, `TYPE=minor`, or `TYPE=major` to update the version in `Cargo.toml` and `Cargo.lock`. For the first release of the current version, use `make release TYPE=current`. This requires Python 3.11 or newer and checks for an existing local tag. Review and commit the changes, push the commit, then run the printed `git tag` and `git push` commands. Check the remote for an existing tag before publishing. The release is published before the tap is updated, so a failed tap or AUR update leaves the GitHub release available; fix the issue and rerun the failed job. Local setup does not push commits, publish a release, or upload credentials. Protect `main` and require CI in your repository settings if desired.

The application source is MIT licensed. Its UI is made with Slint, which has its own [licensing options](https://slint.dev/license); dependencies retain their respective licenses.
