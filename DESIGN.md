# Design decisions

| Concern | Chosen direction | Reason / boundary |
| --- | --- | --- |
| Linux and macOS UI | Rust + Slint | Shared compiled interface; no Python or bundled browser engine. |
| Runtime cost | Launch from Hyprland/AeroSpace; exit on dismissal | Existing window manager owns the shortcut; no extra idle daemon. |
| Accessibility | Persistent labels, Slint native bridge, shared keyboard/accessibility button behavior | Screen-reader semantics and visual affordances are validated separately; see docs/UI.md. |
| Color | Semantic dark palette with a restrained coral accent | Contrast thresholds are tested from exported theme tokens; selection and status also have text/state cues. |
| Shortcut | Super+Alt+T on Linux; Cmd+Alt+T example on Mac | Preserves browser/terminal Ctrl+Shift+T behavior. Check conflicts on each machine. |
| Task rules | `domain.rs` validates drafts and serializes payloads | No UI, keyring or network dependencies in task policy. |
| Todoist boundary | `api.rs`, injectable HTTP, Secrets and clock | Deterministic API tests; all UI network work stays on one worker thread. |
| OAuth | `oauth2` crate generates state and S256 challenge; loopback public client | Established cryptographic implementation, no client secret or hosted service. |
| Credentials | Native keyring adapter, no disk fallback | Rotated credentials persist before subsequent API work. Failed persistence is retried in the same process. |
| Selected text | Platform-specific capture before focus | No regular clipboard fallback. macOS reads AXSelectedText; Linux reads PRIMARY. |
| Toggle | File lock plus private Unix socket | Prevents multiple dialogs and recovers after a crash without PID-based process killing. |
| Outside dismissal | Hyprland click observer and socket message; native focus loss elsewhere | Mouse-follow focus must not dismiss on hover. OAuth browser focus is exempt. No extra idle daemon or polling. |
| Duplicate checking | Literal title substring over paginated active tasks | No query-language injection. No deletion scope or implicit duplicate prevention. |
| Retry semantics | Reuse the same UUID for unchanged task creation | Avoids duplicate submission during a dialog after ambiguous network failures. |
| Release | Quality gates on Linux + both Mac architectures, then tag artifacts | No production credentials in CI; release publication needs a pushed tag. |

Dependency direction: UI/controller → application service → domain/API contracts. Native keyring, HTTPS, selection capture and local IPC implement the desktop/infrastructure boundaries. No framework-heavy abstraction is introduced around simple task validation.

## Risks and mitigations

- PRIMARY may retain old text after visual deselection. There is no universal Wayland API to establish a live highlight. `--blank` guarantees no carryover.
- macOS apps vary in Accessibility support; absent permission/selection produces an empty title. Never synthesize Copy or reuse a stale clipboard. Selection is not retried after the dialog takes focus.
- macOS cache paths are longer than Linux's, while Unix socket names are length-limited. Paths use a compact per-user application directory; a failed bind is visible rather than starting duplicate instances.
- OAuth callbacks are local, state checked, path/method/Host checked, and time limited. Unknown requests never exchange a code. The temporary server does not log query strings.
- Escape/Cancel during token rotation or submission waits for the worker result and leaves errors visible. Outside dismissal hides immediately, allows in-flight work to finish, logs any failure, then exits. It never leaves a resident background service.
- Blocking HTTPS is isolated on a worker. Connection and request deadlines bound normal failures. The static dialog redraws only when events/animations require it.
- The app is not a full Todoist sync client. It fetches projects/labels on open and active tasks on explicit check; it does not continuously poll or search completed tasks.
- OAuth consent and actual account writes require a real user session and are intentionally excluded from automated tests.

## Validation and remaining work

Use `scripts/check` for deterministic policy, API-contract, IPC, selection and UI tests. `--smoke-test` exercises the real software renderer without account access. `examples/screenshot.rs` captures only sample app pixels.

macOS Keychain prompts, Accessibility consent/selected-text behavior, AeroSpace window placement, and optional signing/notarization require a Mac. CI provides native compilation and automated test coverage, not proof of those permission-driven desktop interactions.

The next account-level check is to click Connect Todoist, approve the browser consent, add one disposable task, and confirm its project, labels, priority and schedule in Todoist. No real task is created during repository setup.
