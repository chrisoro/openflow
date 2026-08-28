# Desktop-presence lifecycle verification record

Issue: 11 — Verify desktop-presence lifecycle regressions
Record status: implementation evidence prepared; maintainer smoke acceptance is pending.

## Scope and evidence rules

The desktop-presence authority reports requests accepted or rejected by its adapter. Those results are command outcomes, not proof that macOS has visibly updated the Dock, app switcher, application menu, focus, or menu-bar status item. Visual claims below must be recorded from direct observation on a macOS build.

The existing authority tests in `src-tauri/src/desktop_presence.rs` are the primary automated seam. They exercise an injected platform adapter and cover accepted operations, immediate failures, replacement-before-removal ordering, lifecycle idempotence, runtime-only fallbacks, retry behavior, and preference preservation. This issue adds pure second-instance dispatch tests in `src-tauri/src/lib.rs`, expands settings serialization evidence in `src-tauri/src/settings.rs`, and adds settings-store reset evidence in `src/stores/settingsStore.test.ts`.

## Environment

- Current development machine: macOS 26.6.2 (Darwin 25.6.0), arm64.
- This record does not claim that a packaged app was launched or that any visual smoke scenario passed on this machine.
- Oldest supported macOS endpoint: macOS 11 (the configured deployment target); pending maintainer availability and acceptance.
- Newest supported macOS endpoint: pending a current packaged-app smoke run and acceptance, even though the development host reports macOS 26.6.2.
- Windows build and Ubuntu test-job evidence: pending CI. The local Apple Silicon compile gate is recorded below.

## Automated evidence

### Focused checks for this change

Run these commands from `src-tauri/`:

```text
cargo test --lib second_instance
cargo test --lib desktop_presence_preferences_round_trip_for_every_valid_pair
cargo test --lib invalid_stored_desktop_presence_pair_is_repaired_by_enabling_dock
cargo test --lib settings::tests::default_settings_enable_both_desktop_presence_affordances
```

Run this command from the repository root:

```text
bun test src/stores/settingsStore.test.ts
```

The focused manifest owned by this slice is:

- `src-tauri/src/lib.rs`: `ordinary_second_instance_activation_dispatches_to_settings`, `second_instance_remote_controls_dispatch_to_their_existing_actions`, `second_instance_dispatch_preserves_remote_control_precedence`.
- `src-tauri/src/settings.rs`: `default_settings_enable_both_desktop_presence_affordances`, `legacy_settings_default_show_in_dock_without_migration`, `desktop_presence_preferences_round_trip_for_menu_bar_only_mode`, `desktop_presence_preferences_round_trip_for_every_valid_pair`, `invalid_stored_desktop_presence_pair_is_repaired_by_enabling_dock`.
- `src/stores/settingsStore.test.ts`: all tests in `desktop presence store updates`, including the individual menu-bar reset, individual Dock reset, and combined presence-default restoration paths.

Focused implementation checks run locally on 2026-08-28:

- `cargo test --lib second_instance`: 3 passed, 0 failed.
- `cargo test --lib desktop_presence_preferences_round_trip_for_every_valid_pair`: 1 passed, 0 failed.
- `cargo test --lib invalid_stored_desktop_presence_pair_is_repaired_by_enabling_dock`: 1 passed, 0 failed.
- `cargo test --lib settings::tests::default_settings_enable_both_desktop_presence_affordances`: 1 passed, 0 failed.
- `bun test src/stores/settingsStore.test.ts`: 7 passed, 0 failed. The two rejection-path tests intentionally log their returned errors while asserting the UI state and feedback; those logs are expected.

The detached validator should rerun the complete affected manifest, including the existing authority module selector and any platform/build checks. A compiler warning is not a behavioral failure; failures in these selectors must be repaired before the issue is accepted.

Complete affected Rust selectors for validation are `tests`, `settings::tests`, and `desktop_presence::tests`; the complete frontend selector is the full `src/stores/settingsStore.test.ts` file.

### Final local validation

Run on 2026-08-28:

- `cd src-tauri && cargo test`: passed, 409 tests, 0 failed.
- `bun run test:unit`: passed, 15 tests and 35 assertions, 0 failed.
- `bun run lint`: passed with one pre-existing unused-disable warning in `src/devAutomation.ts`.
- `bun run build`: passed after replacing unsupported test-only matcher typings.
- `bun run format:check`: passed before the final repository-formatting run.
- `bun run tauri build --no-bundle --target aarch64-apple-darwin`: passed and produced `src-tauri/target/aarch64-apple-darwin/release/openflow`.
- `bun run tauri build --target aarch64-apple-darwin`: compiled and produced the `.app`, DMG, and updater archive, then exited 1 because `TAURI_SIGNING_PRIVATE_KEY` is unavailable. This is a packaging-credential failure, not a compile failure; signed packaging remains a maintainer/CI gate.

The Windows native build and Ubuntu `cargo test` job cannot be truthfully marked passed from this macOS workspace. Add their CI links under Endpoint acceptance before merge.

### Existing authority evidence to execute or cite

Run the full authority module selector from `src-tauri/`:

```text
cargo test --lib desktop_presence::tests
```

The existing test names provide evidence for:

- both-enabled startup, menu-bar-only, Dock-only, Settings show/focus/close, and idempotent reapply;
- every valid-pair transition and replacement-before-removal ordering;
- disabled/disabled atomic rejection and unchanged runtime state;
- accepted and immediately rejected menu-bar and activation-policy operations;
- `--no-tray` and menu-bar construction/show failure Dock fallbacks;
- no preference mutation during runtime fallback and retry on later reconciliation.

The classifier and dispatcher are pure. The production single-instance callback uses the same dispatcher and its Tauri target, preserving the historical precedence: `--toggle-transcription`, then `--toggle-post-process`, then `--cancel`, otherwise ordinary activation shows/focuses Settings. Dispatch tests assert the exact transcribe binding/source, post-process binding/source, cancel action, and Settings action without claiming process-level visual behavior.

For the non-presence regression half, the final `cargo test` run executed the existing transcription-coordinator regressions as part of its 409 passing tests. The equivalent focused selector is:

```text
cargo test --lib transcription_coordinator::tests
```

The final `bun run test:unit` run also executed the desktop-presence view tests that assert Windows and Linux retain only the existing tray control, along with the macOS settings behavior tests. Authority tests cover the unconfigured both-enabled default and both configured single-affordance modes. An ordinary end-to-end dictation smoke remains a required manual check below; no unit test in this record claims to replace it.

## macOS smoke matrix

Run against a packaged macOS build. Record direct observations in the Result and Notes columns, and identify the tested OS/build. “Pass” means the described observation was made; “Pending” means no observation has been supplied yet.

| Scenario                           | Direct observation required                                                                                                                                        | Result  | Notes / maintainer initials                                                                                                 |
| ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------- | --------------------------------------------------------------------------------------------------------------------------- |
| Both icons default                 | Menu-bar item and Dock icon are visible after ordinary startup; Settings opens.                                                                                    | Pending |                                                                                                                             |
| Menu-bar-only selection            | Disable “Show in Dock” while menu-bar icon remains enabled; Dock icon and app-switcher presence are observed directly.                                             | Pending |                                                                                                                             |
| Menu-bar-only Settings usability   | Settings remains usable while menu-bar-only is active; controls can be changed and window can be focused.                                                          | Pending |                                                                                                                             |
| Dock-only selection                | Disable menu-bar icon while Dock remains enabled; Dock icon and app-switcher presence are observed directly.                                                       | Pending |                                                                                                                             |
| Rejected disabled/disabled input   | Attempt to disable the remaining affordance; both controls remain unchanged and the specified group-level guidance is visible/announced.                           | Pending |                                                                                                                             |
| Immediate pair changes             | Exercise both directions through all valid pairs: both → menu-bar-only → both → Dock-only → both, and menu-bar-only ↔ Dock-only.                                  | Pending |                                                                                                                             |
| Settings show/focus                | Open or focus Settings from the menu bar and Dock; menu-bar-only must not restore Dock presence.                                                                   | Pending |                                                                                                                             |
| Settings close                     | Close the Settings window; it hides/returns to the configured affordance without an unexpected Dock restoration.                                                   | Pending |                                                                                                                             |
| macOS reopen                       | Use the macOS reopen action; Settings appears/focuses and the configured desktop presence remains intact.                                                          | Pending |                                                                                                                             |
| Restart persistence: menu-bar-only | Quit/relaunch after saving menu-bar-only; observe the same presence and Settings recovery.                                                                         | Pending |                                                                                                                             |
| Restart persistence: Dock-only     | Quit/relaunch after saving Dock-only; observe the same presence and Settings recovery.                                                                             | Pending |                                                                                                                             |
| Individual reset                   | Exercise each presence preference's supported reset/default-restoration path; each returns to enabled without an invalid intermediate state.                       | Pending | Record the actual product or harness path used; the store-level paths are covered automatically.                            |
| Full reset                         | Restore both presence defaults through the supported maintainer/UI path; both affordances are enabled immediately and after one restart.                           | Pending | Confirm the product path used; this repository has no separate full-reset command beyond per-setting reset/default loading. |
| Start-hidden                       | Launch with `--start-hidden` for each valid pair; Settings stays hidden only when a persistent reopening affordance was directly observed.                         | Pending |                                                                                                                             |
| `--no-tray`                        | Launch with `--no-tray`; menu bar is suppressed for that run, Dock recovery is observed, and saved preferences are unchanged on the next normal launch.            | Pending |                                                                                                                             |
| Ordinary second launch             | Launch a second ordinary instance; existing Settings is shown/focused and menu-bar-only does not gain Dock presence.                                               | Pending |                                                                                                                             |
| Remote-control second launch       | Launch one representative remote-control command (for example `--toggle-transcription`); action routes to the running instance without changing resolved presence. | Pending |                                                                                                                             |
| Reset then restart                 | After reset, restart once and observe both icons/default reopening behavior.                                                                                       | Pending |                                                                                                                             |
| End-to-end dictation               | With defaults and with a configured presence mode, run hotkey → capture → transcription → cleanup (if enabled) → injection.                                        | Pending | Existing M0 dictation convention/evidence may be cited as historical context, but a current smoke is required.              |
| Application menu                   | Directly observe whether the application menu is present in each relevant mode; do not generalize beyond this build/OS.                                            | Pending |                                                                                                                             |
| App switcher                       | Directly observe `Cmd+Tab` membership in menu-bar-only and Dock-only modes; record only what was seen.                                                             | Pending |                                                                                                                             |
| Focus behavior                     | Directly observe focus after second launch, reopen, show, and close/reopen flows.                                                                                  | Pending |                                                                                                                             |
| Menu-bar behavior                  | Directly observe status-item presence and interaction after startup, transition, restart, and fallback runs.                                                       | Pending |                                                                                                                             |

## Endpoint acceptance

- Oldest supported macOS version tested: `TODO — macOS 11 version/build or unavailable`.
- Newest supported macOS version tested: `TODO — version/build or unavailable`.
- If either endpoint is unavailable, human maintainer acceptance is required here: `TODO — name/date/acceptance`.
- Native Apple Silicon compile gate: passed locally with `bun run tauri build --no-bundle --target aarch64-apple-darwin`.
- Signed Apple Silicon package gate: pending signing credentials; unsigned bundles were produced before the updater-signature failure.
- Windows gated build: `TODO — command, result, CI/build link`.
- Ubuntu platform-independent Rust tests: `TODO — CI result/link`.

No manual menu-bar failure induction is required. The injected adapter tests already exercise construction/show rejection, fallback ordering, immediate operation outcomes, and preservation of valid saved preferences; the smoke matrix covers ordinary visual presence and recovery behavior.
