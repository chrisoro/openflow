//! The macOS desktop-presence authority.
//!
//! This module owns the intent-level reconciliation of the menu-bar item and
//! activation policy.  Tauri calls live in the private production adapter so
//! the state machine can be tested without constructing a Tauri application.
//! A successful adapter call means that Tauri accepted the command; it does
//! not claim that AppKit has visibly completed the requested change.

use std::sync::Mutex;

use tauri::AppHandle;

const INVALID_DESKTOP_PRESENCE_ERROR: &str =
    "OpenFlow must remain available from either the menu bar or Dock. Turn on the other option first.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum DesktopPresenceErrorKind {
    InvalidCombination,
    OperationFailure,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, specta::Type)]
pub(crate) struct DesktopPresenceError {
    pub(crate) kind: DesktopPresenceErrorKind,
    pub(crate) message: String,
}

impl DesktopPresenceError {
    fn invalid_combination() -> Self {
        Self {
            kind: DesktopPresenceErrorKind::InvalidCombination,
            message: INVALID_DESKTOP_PRESENCE_ERROR.to_string(),
        }
    }

    pub(crate) fn operation_failure(message: impl Into<String>) -> Self {
        Self {
            kind: DesktopPresenceErrorKind::OperationFailure,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for DesktopPresenceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

fn validate_preferences(show_menu_bar: bool, show_dock: bool) -> Result<(), DesktopPresenceError> {
    if show_menu_bar || show_dock {
        Ok(())
    } else {
        Err(DesktopPresenceError::invalid_combination())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ActivationPolicy {
    Regular,
    Accessory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ResolvedPresence {
    /// Whether the authority requested that the menu-bar item be visible.
    pub(crate) menu_bar: bool,
    /// Whether the authority requested Dock presence.
    pub(crate) dock: bool,
    /// The activation policy required by the requested presence.
    pub(crate) activation_policy: ActivationPolicy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RuntimeFallback {
    /// A runtime constraint or failed menu-bar operation requires the Dock as
    /// the reopening affordance. Persisted preferences are not changed.
    Dock,
    /// A failed Regular-policy request requires retaining the menu-bar item.
    MenuBar,
}

/// Why a runtime fallback was selected. The operation results in the same
/// reconciliation record retain the individual native command outcomes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RuntimeFallbackCause {
    NoTray,
    MenuBarConstructionFailed(String),
    MenuBarShowFailed(String),
    MenuBarHideFailed(String),
    ActivationPolicyFailed(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Operation {
    MenuBarVisibility(bool),
    ActivationPolicy(ActivationPolicy),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum OperationOutcome {
    Accepted,
    Rejected(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OperationResult {
    pub(crate) operation: Operation,
    pub(crate) outcome: OperationOutcome,
}

/// A reconciliation result describes requested presence and immediate command
/// outcomes only. It deliberately does not claim visual verification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReconcileResult {
    pub(crate) requested: ResolvedPresence,
    pub(crate) operations: Vec<OperationResult>,
    pub(crate) active_fallback: Option<RuntimeFallback>,
    pub(crate) fallback_cause: Option<RuntimeFallbackCause>,
    pub(crate) safe_reopening_affordance: bool,
}

impl ReconcileResult {
    pub(crate) fn first_rejection(&self) -> Option<&str> {
        self.operations
            .iter()
            .find_map(|operation| match &operation.outcome {
                OperationOutcome::Rejected(error) => Some(error.as_str()),
                OperationOutcome::Accepted => None,
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StartupIntent {
    pub(crate) show_menu_bar: bool,
    pub(crate) show_dock: bool,
    pub(crate) start_hidden: bool,
    pub(crate) force_show: bool,
    pub(crate) no_tray: bool,
}

/// Callers describe lifecycle and preference intent. They never select an
/// activation policy directly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PresenceIntent {
    Startup(StartupIntent),
    SettingsShown,
    SettingsHidden,
    MenuBarPreferenceChanged(bool),
    DockPreferenceChanged(bool),
    Reapply,
}

#[derive(Debug)]
struct ManagedState {
    show_menu_bar: bool,
    show_dock: bool,
    no_tray: bool,
    settings_window_visible: bool,
    accepted_menu_bar: Option<bool>,
    accepted_activation_policy: Option<ActivationPolicy>,
    last_requested: Option<ResolvedPresence>,
    active_fallback: Option<RuntimeFallback>,
    fallback_cause: Option<RuntimeFallbackCause>,
    menu_bar_construction_error: Option<String>,
}

impl Default for ManagedState {
    fn default() -> Self {
        Self {
            show_menu_bar: true,
            show_dock: true,
            no_tray: false,
            settings_window_visible: false,
            accepted_menu_bar: None,
            accepted_activation_policy: None,
            last_requested: None,
            active_fallback: None,
            fallback_cause: None,
            menu_bar_construction_error: None,
        }
    }
}

/// Private adapter seam around Tauri's menu-bar and activation-policy calls.
trait PlatformAdapter: Send {
    fn set_menu_bar_visible(&mut self, visible: bool) -> Result<(), String>;
    fn set_activation_policy(&mut self, policy: ActivationPolicy) -> Result<(), String>;
}

pub(crate) struct DesktopPresenceAuthority {
    adapter: Box<dyn PlatformAdapter>,
    state: ManagedState,
}

enum MenuBarFailure {
    Construction(String),
    Operation(String),
}

impl DesktopPresenceAuthority {
    fn new(adapter: Box<dyn PlatformAdapter>) -> Self {
        Self {
            adapter,
            state: ManagedState::default(),
        }
    }

    #[cfg(test)]
    fn new_with_menu_bar_construction_error(
        adapter: Box<dyn PlatformAdapter>,
        error: impl Into<String>,
    ) -> Self {
        let mut authority = Self::new(adapter);
        authority.state.accepted_menu_bar = Some(false);
        authority.state.menu_bar_construction_error = Some(error.into());
        authority
    }

    #[cfg(test)]
    fn preferences(&self) -> (bool, bool) {
        (self.state.show_menu_bar, self.state.show_dock)
    }

    fn apply_validated_preferences(
        &mut self,
        show_menu_bar: bool,
        show_dock: bool,
    ) -> ReconcileResult {
        self.state.show_menu_bar = show_menu_bar;
        self.state.show_dock = show_dock;
        self.reconcile_resolved()
    }

    /// Validate and apply a complete preference pair before reconciling it.
    /// Keeping the pair together prevents an intermediate disabled/disabled
    /// state and makes preference transitions atomic at the authority seam.
    #[cfg(test)]
    pub(crate) fn update_preferences(
        &mut self,
        show_menu_bar: bool,
        show_dock: bool,
    ) -> Result<ReconcileResult, DesktopPresenceError> {
        validate_preferences(show_menu_bar, show_dock)?;
        let result = self.apply_validated_preferences(show_menu_bar, show_dock);
        match result.first_rejection() {
            Some(error) => Err(DesktopPresenceError::operation_failure(error)),
            None => Ok(result),
        }
    }

    fn reconcile(&mut self, intent: PresenceIntent) -> ReconcileResult {
        match intent {
            PresenceIntent::Startup(startup) => {
                self.state.show_menu_bar = startup.show_menu_bar;
                self.state.show_dock = startup.show_dock;
                self.state.no_tray = startup.no_tray;

                // A hidden launch is valid whenever a persistent reopening
                // affordance is available. The Dock preference and the
                // --no-tray runtime fallback both count, even when Settings
                // itself is not visible yet.
                let reopening_affordance = (startup.show_menu_bar && !startup.no_tray)
                    || startup.show_dock
                    || startup.no_tray;
                self.state.settings_window_visible =
                    startup.force_show || !startup.start_hidden || !reopening_affordance;
            }
            PresenceIntent::SettingsShown => {
                self.state.settings_window_visible = true;
            }
            PresenceIntent::SettingsHidden => {
                self.state.settings_window_visible = false;
            }
            PresenceIntent::MenuBarPreferenceChanged(enabled) => {
                self.state.show_menu_bar = enabled;
            }
            PresenceIntent::DockPreferenceChanged(enabled) => {
                self.state.show_dock = enabled;
            }
            PresenceIntent::Reapply => {}
        }

        self.reconcile_resolved()
    }

    fn reconcile_resolved(&mut self) -> ReconcileResult {
        let menu_bar = self.state.show_menu_bar && !self.state.no_tray;
        // Settings visibility does not change desktop presence. In particular,
        // menu-bar-only mode remains menu-bar-only while Settings is shown.
        // --no-tray and a disabled menu bar require the Dock as the runtime
        // reopening fallback, even if the persisted Dock preference is off.
        let dock = self.state.show_dock || !menu_bar;
        let activation_policy = if dock {
            ActivationPolicy::Regular
        } else {
            ActivationPolicy::Accessory
        };
        let preferred = ResolvedPresence {
            menu_bar,
            dock,
            activation_policy,
        };

        self.state.active_fallback = if self.state.no_tray {
            Some(RuntimeFallback::Dock)
        } else {
            None
        };
        self.state.fallback_cause = if self.state.no_tray {
            Some(RuntimeFallbackCause::NoTray)
        } else {
            None
        };

        let mut operations = Vec::new();

        if activation_policy == ActivationPolicy::Accessory {
            // Menu-bar-only mode must establish the item before requesting
            // Accessory, otherwise an immediate failure could leave no way to
            // reopen Settings.
            if let Err(failure) = self.ensure_menu_bar(true, &mut operations) {
                self.state.active_fallback = Some(RuntimeFallback::Dock);
                self.state.fallback_cause = Some(failure.dock_fallback_cause());
                // A failed menu-bar show must not be followed by Accessory.
                // Request Regular as the best-effort Dock fallback.
                let _ =
                    self.ensure_activation_policy(ActivationPolicy::Regular, &mut operations, true);
            } else if let Err(error) =
                self.ensure_activation_policy(ActivationPolicy::Accessory, &mut operations, false)
            {
                // The menu-bar item was accepted, so retaining it is the safe
                // fallback when Accessory is rejected.
                self.state.active_fallback = Some(RuntimeFallback::MenuBar);
                self.state.fallback_cause =
                    Some(RuntimeFallbackCause::ActivationPolicyFailed(error));
            }
        } else {
            // Regular must be accepted before removing the menu-bar item.
            let removing_menu_bar =
                !preferred.menu_bar && self.state.accepted_menu_bar != Some(false);
            let regular_result = self.ensure_activation_policy(
                ActivationPolicy::Regular,
                &mut operations,
                removing_menu_bar,
            );
            if preferred.menu_bar || regular_result.is_ok() {
                if let Err(failure) = self.ensure_menu_bar(preferred.menu_bar, &mut operations) {
                    if preferred.menu_bar {
                        // A failed menu-bar show leaves the requested Dock as
                        // the durable recovery affordance.
                        self.state.active_fallback = Some(RuntimeFallback::Dock);
                        self.state.fallback_cause = Some(failure.dock_fallback_cause());
                    } else {
                        // An extra visible menu-bar item is safe; keep it as
                        // the recovery affordance and retry later.
                        self.state.active_fallback = Some(RuntimeFallback::MenuBar);
                        self.state.fallback_cause = Some(failure.menu_bar_fallback_cause());
                    }
                } else if let Err(error) = regular_result {
                    // The menu-bar item remains available, so it is the safe
                    // fallback when Regular was rejected.
                    self.state.active_fallback = Some(RuntimeFallback::MenuBar);
                    self.state.fallback_cause =
                        Some(RuntimeFallbackCause::ActivationPolicyFailed(error));
                }
            } else {
                // Do not remove the menu-bar item after an immediate Regular
                // failure: it is the only known reopening affordance. On the
                // first Dock-only startup the tray was constructed visible
                // before this authority ran, so retain that known-safe state.
                if self.state.accepted_menu_bar.is_none() {
                    self.state.accepted_menu_bar = Some(true);
                }
                self.state.active_fallback = Some(RuntimeFallback::MenuBar);
                self.state.fallback_cause = Some(RuntimeFallbackCause::ActivationPolicyFailed(
                    regular_result
                        .expect_err("regular result was checked as rejected")
                        .to_string(),
                ));
            }
        }

        let requested = self.requested_after_fallback(preferred);
        self.state.last_requested = Some(requested);

        ReconcileResult {
            requested,
            operations,
            active_fallback: self.state.active_fallback,
            fallback_cause: self.state.fallback_cause.clone(),
            safe_reopening_affordance: self.safe_reopening_affordance(),
        }
    }

    fn ensure_menu_bar(
        &mut self,
        visible: bool,
        operations: &mut Vec<OperationResult>,
    ) -> Result<(), MenuBarFailure> {
        if self.state.accepted_menu_bar == Some(visible) {
            return Ok(());
        }

        let operation = Operation::MenuBarVisibility(visible);
        let result = if visible {
            if let Some(error) = self.state.menu_bar_construction_error.take() {
                Err(MenuBarFailure::Construction(error))
            } else {
                self.adapter
                    .set_menu_bar_visible(visible)
                    .map_err(MenuBarFailure::Operation)
            }
        } else {
            self.adapter
                .set_menu_bar_visible(visible)
                .map_err(MenuBarFailure::Operation)
        };

        match result {
            Ok(()) => {
                self.state.accepted_menu_bar = Some(visible);
                operations.push(OperationResult {
                    operation,
                    outcome: OperationOutcome::Accepted,
                });
                Ok(())
            }
            Err(failure) => {
                let error = failure.error().to_string();
                operations.push(OperationResult {
                    operation,
                    outcome: OperationOutcome::Rejected(error),
                });
                Err(failure)
            }
        }
    }

    fn ensure_activation_policy(
        &mut self,
        policy: ActivationPolicy,
        operations: &mut Vec<OperationResult>,
        force: bool,
    ) -> Result<(), String> {
        if !force && self.state.accepted_activation_policy == Some(policy) {
            return Ok(());
        }

        let operation = Operation::ActivationPolicy(policy);
        match self.adapter.set_activation_policy(policy) {
            Ok(()) => {
                self.state.accepted_activation_policy = Some(policy);
                operations.push(OperationResult {
                    operation,
                    outcome: OperationOutcome::Accepted,
                });
                Ok(())
            }
            Err(error) => {
                operations.push(OperationResult {
                    operation,
                    outcome: OperationOutcome::Rejected(error.clone()),
                });
                Err(error)
            }
        }
    }

    fn requested_after_fallback(&self, preferred: ResolvedPresence) -> ResolvedPresence {
        match self.state.active_fallback {
            Some(RuntimeFallback::Dock) => ResolvedPresence {
                menu_bar: false,
                dock: true,
                activation_policy: ActivationPolicy::Regular,
            },
            Some(RuntimeFallback::MenuBar) => ResolvedPresence {
                menu_bar: true,
                dock: preferred.dock,
                activation_policy: if preferred.dock {
                    ActivationPolicy::Regular
                } else {
                    preferred.activation_policy
                },
            },
            None => preferred,
        }
    }

    fn safe_reopening_affordance(&self) -> bool {
        self.state.accepted_menu_bar == Some(true)
            || self.state.accepted_activation_policy == Some(ActivationPolicy::Regular)
    }
}

impl MenuBarFailure {
    fn error(&self) -> &str {
        match self {
            Self::Construction(error) | Self::Operation(error) => error,
        }
    }

    fn dock_fallback_cause(&self) -> RuntimeFallbackCause {
        match self {
            Self::Construction(error) => {
                RuntimeFallbackCause::MenuBarConstructionFailed(error.clone())
            }
            Self::Operation(error) => RuntimeFallbackCause::MenuBarShowFailed(error.clone()),
        }
    }

    fn menu_bar_fallback_cause(&self) -> RuntimeFallbackCause {
        RuntimeFallbackCause::MenuBarHideFailed(self.error().to_string())
    }
}

#[cfg(target_os = "macos")]
struct TauriPlatformAdapter {
    app: AppHandle,
}

#[cfg(target_os = "macos")]
impl PlatformAdapter for TauriPlatformAdapter {
    fn set_menu_bar_visible(&mut self, visible: bool) -> Result<(), String> {
        use tauri::tray::TrayIcon;
        use tauri::Manager;

        if let Some(tray) = self.app.try_state::<TrayIcon>() {
            return tray.set_visible(visible).map_err(|error| error.to_string());
        }

        if !visible {
            return Err("menu-bar item is unavailable".to_string());
        }

        let tray = crate::tray::build_tray_icon(&self.app)?;
        self.app.manage(tray);
        crate::tray::update_tray_menu(&self.app, &crate::tray::TrayIconState::Idle, None);

        self.app
            .try_state::<TrayIcon>()
            .ok_or_else(|| "menu-bar item is unavailable".to_string())?
            .set_visible(true)
            .map_err(|error| error.to_string())
    }

    fn set_activation_policy(&mut self, policy: ActivationPolicy) -> Result<(), String> {
        let policy = match policy {
            ActivationPolicy::Regular => tauri::ActivationPolicy::Regular,
            ActivationPolicy::Accessory => tauri::ActivationPolicy::Accessory,
        };
        self.app
            .set_activation_policy(policy)
            .map_err(|error| error.to_string())
    }
}

/// Install the production authority after attempting to construct the tray
/// item. A construction error is retained as a pending, retryable fallback.
#[cfg(target_os = "macos")]
pub(crate) fn install(app: &AppHandle, menu_bar_construction_error: Option<String>) {
    use tauri::Manager;

    let mut authority =
        DesktopPresenceAuthority::new(Box::new(TauriPlatformAdapter { app: app.clone() }));
    if let Some(error) = menu_bar_construction_error {
        authority.state.accepted_menu_bar = Some(false);
        authority.state.menu_bar_construction_error = Some(error);
    }
    app.manage(Mutex::new(authority));
}

/// Reconcile a lifecycle or preference intent through the managed authority.
#[cfg(target_os = "macos")]
pub(crate) fn reconcile(
    app: &AppHandle,
    intent: PresenceIntent,
) -> Result<ReconcileResult, String> {
    use tauri::Manager;

    let authority = app.state::<Mutex<DesktopPresenceAuthority>>();
    authority
        .lock()
        .map_err(|_| "desktop presence authority lock poisoned".to_string())
        .map(|mut authority| authority.reconcile(intent))
}

/// Validate, persist, and reconcile a complete preference pair through the
/// managed authority. The authority lock covers the whole transaction so an
/// invalid pair cannot change settings or runtime state, and a valid pair is
/// persisted before native operations are attempted.
#[cfg(target_os = "macos")]
pub(crate) fn update_preferences(
    app: &AppHandle,
    show_menu_bar: bool,
    show_dock: bool,
) -> Result<ReconcileResult, DesktopPresenceError> {
    use tauri::Manager;

    let authority = app.state::<Mutex<DesktopPresenceAuthority>>();
    let mut authority = authority.lock().map_err(|_| {
        DesktopPresenceError::operation_failure("desktop presence authority lock poisoned")
    })?;

    validate_preferences(show_menu_bar, show_dock)?;

    let mut settings = crate::settings::get_settings(app);
    settings.show_tray_icon = show_menu_bar;
    settings.show_in_dock = show_dock;
    crate::settings::write_settings(app, settings);

    let result = authority.apply_validated_preferences(show_menu_bar, show_dock);
    match result.first_rejection() {
        Some(error) => Err(DesktopPresenceError::operation_failure(error)),
        None => Ok(result),
    }
}

/// Reconcile a lifecycle intent and log immediate failures for callers whose
/// lifecycle operation cannot return an application error. The result still
/// records command acceptance versus rejection; neither path claims visual
/// verification.
#[cfg(target_os = "macos")]
pub(crate) fn reconcile_and_log(
    app: &AppHandle,
    intent: PresenceIntent,
) -> Option<ReconcileResult> {
    match reconcile(app, intent) {
        Ok(result) => {
            if let Some(cause) = &result.fallback_cause {
                log::warn!(
                    "Desktop presence runtime fallback {:?} selected for {:?}; immediate operations: {:?}",
                    cause,
                    result.requested,
                    result.operations
                );
            }
            if let Some(error) = result.first_rejection() {
                log::error!("Failed to reconcile desktop presence: {}", error);
            }
            Some(result)
        }
        Err(error) => {
            log::error!("Failed to reconcile desktop presence: {}", error);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct TestAdapter {
        operations: Vec<Operation>,
        reject_activation: bool,
        reject_menu_bar: bool,
        reject_menu_bar_show_count: usize,
        reject_menu_bar_hide: bool,
    }

    impl PlatformAdapter for TestAdapter {
        fn set_menu_bar_visible(&mut self, visible: bool) -> Result<(), String> {
            let operation = Operation::MenuBarVisibility(visible);
            self.operations.push(operation);
            if self.reject_menu_bar
                || (visible && self.reject_menu_bar_show_count > 0)
                || (!visible && self.reject_menu_bar_hide)
            {
                if visible && self.reject_menu_bar_show_count > 0 {
                    self.reject_menu_bar_show_count -= 1;
                }
                Err("menu-bar operation rejected".to_string())
            } else {
                Ok(())
            }
        }

        fn set_activation_policy(&mut self, policy: ActivationPolicy) -> Result<(), String> {
            let operation = Operation::ActivationPolicy(policy);
            self.operations.push(operation);
            if self.reject_activation {
                Err("activation-policy operation rejected".to_string())
            } else {
                Ok(())
            }
        }
    }

    fn startup(start_hidden: bool) -> PresenceIntent {
        PresenceIntent::Startup(StartupIntent {
            show_menu_bar: true,
            show_dock: true,
            start_hidden,
            force_show: false,
            no_tray: false,
        })
    }

    #[test]
    fn normal_startup_requests_menu_bar_and_dock() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter::default()));

        let result = authority.reconcile(startup(false));

        assert_eq!(
            result.requested,
            ResolvedPresence {
                menu_bar: true,
                dock: true,
                activation_policy: ActivationPolicy::Regular,
            }
        );
        assert_eq!(
            result.operations,
            vec![
                OperationResult {
                    operation: Operation::ActivationPolicy(ActivationPolicy::Regular),
                    outcome: OperationOutcome::Accepted,
                },
                OperationResult {
                    operation: Operation::MenuBarVisibility(true),
                    outcome: OperationOutcome::Accepted,
                },
            ]
        );
        assert!(result.safe_reopening_affordance);
    }

    #[test]
    fn dock_only_requests_regular_without_menu_bar() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter::default()));

        let result = authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: false,
            show_dock: true,
            start_hidden: true,
            force_show: false,
            no_tray: false,
        }));

        assert_eq!(
            result.requested,
            ResolvedPresence {
                menu_bar: false,
                dock: true,
                activation_policy: ActivationPolicy::Regular,
            }
        );
        assert!(result.safe_reopening_affordance);
    }

    #[test]
    fn dock_only_settings_survive_serde_into_start_hidden_startup() {
        let mut persisted = crate::settings::get_default_settings();
        persisted.show_tray_icon = false;
        persisted.show_in_dock = true;

        let loaded = serde_json::from_value::<crate::settings::AppSettings>(
            serde_json::to_value(&persisted).expect("settings serialize"),
        )
        .expect("settings deserialize");
        assert!(!loaded.show_tray_icon);
        assert!(loaded.show_in_dock);

        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter::default()));
        let result = authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: loaded.show_tray_icon,
            show_dock: loaded.show_in_dock,
            start_hidden: true,
            force_show: false,
            no_tray: false,
        }));

        assert_eq!(
            result.requested,
            ResolvedPresence {
                menu_bar: false,
                dock: true,
                activation_policy: ActivationPolicy::Regular,
            }
        );
        assert!(result.safe_reopening_affordance);
        assert!(!authority.state.settings_window_visible);
    }

    #[test]
    fn menu_bar_only_requests_menu_bar_before_accessory() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter::default()));

        let result = authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: true,
            show_dock: false,
            start_hidden: true,
            force_show: false,
            no_tray: false,
        }));

        assert_eq!(
            result.requested,
            ResolvedPresence {
                menu_bar: true,
                dock: false,
                activation_policy: ActivationPolicy::Accessory,
            }
        );
        assert_eq!(
            result.operations,
            vec![
                OperationResult {
                    operation: Operation::MenuBarVisibility(true),
                    outcome: OperationOutcome::Accepted,
                },
                OperationResult {
                    operation: Operation::ActivationPolicy(ActivationPolicy::Accessory),
                    outcome: OperationOutcome::Accepted,
                },
            ]
        );
    }

    #[test]
    fn menu_bar_only_reapply_keeps_accessory_without_operations() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter::default()));

        authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: true,
            show_dock: false,
            start_hidden: true,
            force_show: false,
            no_tray: false,
        }));

        let result = authority.reconcile(PresenceIntent::Reapply);

        assert_eq!(
            result.requested,
            ResolvedPresence {
                menu_bar: true,
                dock: false,
                activation_policy: ActivationPolicy::Accessory,
            }
        );
        assert!(result.operations.is_empty());
        assert_eq!(result.active_fallback, None);
    }

    #[test]
    fn settings_lifecycle_does_not_restore_dock_in_menu_bar_only_mode() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter::default()));

        let hidden = authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: true,
            show_dock: false,
            start_hidden: true,
            force_show: false,
            no_tray: false,
        }));
        assert_eq!(
            hidden.operations,
            vec![
                OperationResult {
                    operation: Operation::MenuBarVisibility(true),
                    outcome: OperationOutcome::Accepted,
                },
                OperationResult {
                    operation: Operation::ActivationPolicy(ActivationPolicy::Accessory),
                    outcome: OperationOutcome::Accepted,
                },
            ]
        );

        let shown = authority.reconcile(PresenceIntent::SettingsShown);
        assert_eq!(
            shown.requested,
            ResolvedPresence {
                menu_bar: true,
                dock: false,
                activation_policy: ActivationPolicy::Accessory,
            }
        );
        assert!(shown.operations.is_empty());

        let hidden_again = authority.reconcile(PresenceIntent::SettingsHidden);
        assert_eq!(
            hidden_again.requested,
            ResolvedPresence {
                menu_bar: true,
                dock: false,
                activation_policy: ActivationPolicy::Accessory,
            }
        );
        assert!(hidden_again.operations.is_empty());
    }

    #[test]
    fn repeated_intent_is_idempotent() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter::default()));

        let first = authority.reconcile(startup(false));
        let second = authority.reconcile(PresenceIntent::Reapply);

        assert_eq!(first.operations.len(), 2);
        assert!(second.operations.is_empty());
        assert_eq!(second.requested, first.requested);
    }

    #[test]
    fn regular_policy_is_requested_before_menu_bar_removal() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter::default()));

        authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: true,
            show_dock: false,
            start_hidden: true,
            force_show: false,
            no_tray: false,
        }));
        let result = authority.reconcile(PresenceIntent::MenuBarPreferenceChanged(false));

        assert_eq!(
            result.operations,
            vec![
                OperationResult {
                    operation: Operation::ActivationPolicy(ActivationPolicy::Regular),
                    outcome: OperationOutcome::Accepted,
                },
                OperationResult {
                    operation: Operation::MenuBarVisibility(false),
                    outcome: OperationOutcome::Accepted,
                },
            ]
        );
    }

    #[test]
    fn dock_preference_change_to_menu_bar_only_requests_accessory() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter::default()));

        authority.reconcile(startup(false));
        let result = authority.reconcile(PresenceIntent::DockPreferenceChanged(false));

        assert_eq!(
            result.operations,
            vec![OperationResult {
                operation: Operation::ActivationPolicy(ActivationPolicy::Accessory),
                outcome: OperationOutcome::Accepted,
            }]
        );
    }

    #[test]
    fn pair_update_from_menu_bar_only_to_dock_only_replaces_before_removing() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter::default()));

        authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: true,
            show_dock: false,
            start_hidden: true,
            force_show: false,
            no_tray: false,
        }));

        let result = authority
            .update_preferences(false, true)
            .expect("the Dock-only pair is valid");

        assert_eq!(
            result.operations,
            vec![
                OperationResult {
                    operation: Operation::ActivationPolicy(ActivationPolicy::Regular),
                    outcome: OperationOutcome::Accepted,
                },
                OperationResult {
                    operation: Operation::MenuBarVisibility(false),
                    outcome: OperationOutcome::Accepted,
                },
            ]
        );
        assert_eq!(
            result.requested,
            ResolvedPresence {
                menu_bar: false,
                dock: true,
                activation_policy: ActivationPolicy::Regular,
            }
        );
    }

    #[test]
    fn invalid_pair_update_preserves_resolved_presence_and_runtime_state() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter::default()));
        let before = authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: true,
            show_dock: false,
            start_hidden: true,
            force_show: false,
            no_tray: false,
        }));

        let result = authority.update_preferences(false, false);

        assert_eq!(result, Err(DesktopPresenceError::invalid_combination()));
        let after = authority.reconcile(PresenceIntent::Reapply);
        assert_eq!(after.requested, before.requested);
        assert!(after.operations.is_empty());
    }

    #[test]
    fn pair_updates_cover_every_valid_transition() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter::default()));
        authority.reconcile(startup(false));

        let transitions = [
            (
                (true, false),
                vec![Operation::ActivationPolicy(ActivationPolicy::Accessory)],
            ),
            (
                (false, true),
                vec![
                    Operation::ActivationPolicy(ActivationPolicy::Regular),
                    Operation::MenuBarVisibility(false),
                ],
            ),
            ((true, true), vec![Operation::MenuBarVisibility(true)]),
            (
                (false, true),
                vec![
                    Operation::ActivationPolicy(ActivationPolicy::Regular),
                    Operation::MenuBarVisibility(false),
                ],
            ),
            (
                (true, false),
                vec![
                    Operation::MenuBarVisibility(true),
                    Operation::ActivationPolicy(ActivationPolicy::Accessory),
                ],
            ),
            (
                (true, true),
                vec![Operation::ActivationPolicy(ActivationPolicy::Regular)],
            ),
        ];

        for ((show_menu_bar, show_dock), expected_operations) in transitions {
            let result = authority
                .update_preferences(show_menu_bar, show_dock)
                .expect("every listed pair is valid");
            assert_eq!(
                result
                    .operations
                    .iter()
                    .map(|operation| operation.operation)
                    .collect::<Vec<_>>(),
                expected_operations
            );
        }
    }

    #[test]
    fn rejected_accessory_keeps_menu_bar_as_runtime_fallback() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter {
            reject_activation: true,
            ..TestAdapter::default()
        }));

        let result = authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: true,
            show_dock: false,
            start_hidden: true,
            force_show: false,
            no_tray: false,
        }));

        assert_eq!(result.active_fallback, Some(RuntimeFallback::MenuBar));
        assert!(result.safe_reopening_affordance);
        assert_eq!(
            result.first_rejection(),
            Some("activation-policy operation rejected")
        );
    }

    #[test]
    fn rejected_regular_policy_preserves_menu_bar() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter {
            reject_activation: true,
            ..TestAdapter::default()
        }));

        authority.reconcile(startup(true));
        let result = authority.reconcile(PresenceIntent::MenuBarPreferenceChanged(false));

        assert_eq!(
            result.operations,
            vec![OperationResult {
                operation: Operation::ActivationPolicy(ActivationPolicy::Regular),
                outcome: OperationOutcome::Rejected(
                    "activation-policy operation rejected".to_string(),
                ),
            }]
        );
        assert_eq!(result.active_fallback, Some(RuntimeFallback::MenuBar));
        assert!(result.safe_reopening_affordance);
        assert!(result.first_rejection().is_some());
    }

    #[test]
    fn rejected_regular_policy_on_dock_only_startup_retains_menu_bar_fallback() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter {
            reject_activation: true,
            ..TestAdapter::default()
        }));

        let result = authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: false,
            show_dock: true,
            start_hidden: true,
            force_show: false,
            no_tray: false,
        }));

        assert_eq!(
            result.operations,
            vec![OperationResult {
                operation: Operation::ActivationPolicy(ActivationPolicy::Regular),
                outcome: OperationOutcome::Rejected(
                    "activation-policy operation rejected".to_string(),
                ),
            }]
        );
        assert_eq!(result.active_fallback, Some(RuntimeFallback::MenuBar));
        assert!(result.safe_reopening_affordance);
    }

    #[test]
    fn rejected_menu_bar_hide_keeps_the_extra_menu_bar_fallback() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter {
            reject_menu_bar_hide: true,
            ..TestAdapter::default()
        }));

        authority.reconcile(startup(false));
        let result = authority.reconcile(PresenceIntent::MenuBarPreferenceChanged(false));

        assert_eq!(
            result.operations,
            vec![
                OperationResult {
                    operation: Operation::ActivationPolicy(ActivationPolicy::Regular),
                    outcome: OperationOutcome::Accepted,
                },
                OperationResult {
                    operation: Operation::MenuBarVisibility(false),
                    outcome: OperationOutcome::Rejected("menu-bar operation rejected".to_string()),
                },
            ]
        );
        assert_eq!(result.active_fallback, Some(RuntimeFallback::MenuBar));
        assert!(result.safe_reopening_affordance);
        assert_eq!(
            result.first_rejection(),
            Some("menu-bar operation rejected")
        );
    }

    #[test]
    fn rejected_menu_bar_show_requests_regular_fallback_and_skips_accessory() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter {
            reject_menu_bar: true,
            ..TestAdapter::default()
        }));

        let result = authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: true,
            show_dock: false,
            start_hidden: true,
            force_show: false,
            no_tray: false,
        }));

        assert_eq!(
            result.operations,
            vec![
                OperationResult {
                    operation: Operation::MenuBarVisibility(true),
                    outcome: OperationOutcome::Rejected("menu-bar operation rejected".to_string()),
                },
                OperationResult {
                    operation: Operation::ActivationPolicy(ActivationPolicy::Regular),
                    outcome: OperationOutcome::Accepted,
                },
            ]
        );
        assert_eq!(
            result.requested,
            ResolvedPresence {
                menu_bar: false,
                dock: true,
                activation_policy: ActivationPolicy::Regular,
            }
        );
        assert_eq!(result.active_fallback, Some(RuntimeFallback::Dock));
        assert_eq!(authority.preferences(), (true, false));
        assert_eq!(
            result.fallback_cause,
            Some(RuntimeFallbackCause::MenuBarShowFailed(
                "menu-bar operation rejected".to_string(),
            ))
        );
        assert!(result.safe_reopening_affordance);
        assert!(
            !result.operations.iter().any(|operation| operation.operation
                == Operation::ActivationPolicy(ActivationPolicy::Accessory))
        );
    }

    #[test]
    fn rejected_menu_bar_show_with_dock_preference_keeps_dock_fallback() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter {
            reject_menu_bar: true,
            ..TestAdapter::default()
        }));

        let result = authority.reconcile(startup(false));

        assert_eq!(result.active_fallback, Some(RuntimeFallback::Dock));
        assert!(result.safe_reopening_affordance);
    }

    #[test]
    fn no_tray_forces_dock_fallback_for_hidden_startup() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter::default()));

        let result = authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: true,
            show_dock: true,
            start_hidden: true,
            force_show: false,
            no_tray: true,
        }));

        assert_eq!(
            result.requested.activation_policy,
            ActivationPolicy::Regular
        );
        assert_eq!(result.active_fallback, Some(RuntimeFallback::Dock));
        assert_eq!(result.fallback_cause, Some(RuntimeFallbackCause::NoTray));
        assert!(result.safe_reopening_affordance);
    }

    #[test]
    fn menu_bar_construction_failure_uses_dock_fallback_and_records_cause() {
        let mut authority = DesktopPresenceAuthority::new_with_menu_bar_construction_error(
            Box::new(TestAdapter::default()),
            "menu-bar construction failed",
        );

        let result = authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: true,
            show_dock: false,
            start_hidden: true,
            force_show: false,
            no_tray: false,
        }));

        assert_eq!(
            result.requested,
            ResolvedPresence {
                menu_bar: false,
                dock: true,
                activation_policy: ActivationPolicy::Regular,
            }
        );
        assert_eq!(result.active_fallback, Some(RuntimeFallback::Dock));
        assert_eq!(authority.preferences(), (true, false));
        assert_eq!(
            result.fallback_cause,
            Some(RuntimeFallbackCause::MenuBarConstructionFailed(
                "menu-bar construction failed".to_string(),
            ))
        );
        assert_eq!(
            result.operations,
            vec![
                OperationResult {
                    operation: Operation::MenuBarVisibility(true),
                    outcome: OperationOutcome::Rejected("menu-bar construction failed".to_string(),),
                },
                OperationResult {
                    operation: Operation::ActivationPolicy(ActivationPolicy::Regular),
                    outcome: OperationOutcome::Accepted,
                },
            ]
        );
    }

    #[test]
    fn construction_failure_retries_menu_bar_on_next_reconciliation() {
        let mut authority = DesktopPresenceAuthority::new_with_menu_bar_construction_error(
            Box::new(TestAdapter::default()),
            "menu-bar construction failed",
        );

        authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: true,
            show_dock: false,
            start_hidden: true,
            force_show: false,
            no_tray: false,
        }));

        let result = authority.reconcile(PresenceIntent::Reapply);

        assert_eq!(
            result.operations,
            vec![
                OperationResult {
                    operation: Operation::MenuBarVisibility(true),
                    outcome: OperationOutcome::Accepted,
                },
                OperationResult {
                    operation: Operation::ActivationPolicy(ActivationPolicy::Accessory),
                    outcome: OperationOutcome::Accepted,
                },
            ]
        );
        assert_eq!(result.active_fallback, None);
        assert_eq!(result.fallback_cause, None);
        assert_eq!(authority.preferences(), (true, false));
    }

    #[test]
    fn menu_bar_show_failure_retries_on_next_reapply_and_preserves_preferences() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter {
            reject_menu_bar_show_count: 1,
            ..TestAdapter::default()
        }));

        let first = authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: true,
            show_dock: false,
            start_hidden: true,
            force_show: false,
            no_tray: false,
        }));

        assert_eq!(
            first.fallback_cause,
            Some(RuntimeFallbackCause::MenuBarShowFailed(
                "menu-bar operation rejected".to_string(),
            ))
        );
        assert_eq!(authority.preferences(), (true, false));

        let retry = authority.reconcile(PresenceIntent::Reapply);

        assert_eq!(
            retry.operations,
            vec![
                OperationResult {
                    operation: Operation::MenuBarVisibility(true),
                    outcome: OperationOutcome::Accepted,
                },
                OperationResult {
                    operation: Operation::ActivationPolicy(ActivationPolicy::Accessory),
                    outcome: OperationOutcome::Accepted,
                },
            ]
        );
        assert_eq!(retry.active_fallback, None);
        assert_eq!(retry.fallback_cause, None);
        assert_eq!(authority.preferences(), (true, false));
    }

    #[test]
    fn no_tray_fallback_preserves_runtime_only_preferences() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter::default()));

        let result = authority.reconcile(PresenceIntent::Startup(StartupIntent {
            show_menu_bar: true,
            show_dock: false,
            start_hidden: true,
            force_show: false,
            no_tray: true,
        }));

        assert_eq!(result.active_fallback, Some(RuntimeFallback::Dock));
        assert_eq!(authority.preferences(), (true, false));
    }

    #[test]
    fn valid_preference_update_surfaces_immediate_platform_failure() {
        let mut authority = DesktopPresenceAuthority::new(Box::new(TestAdapter {
            reject_activation: true,
            ..TestAdapter::default()
        }));

        let result = authority.update_preferences(true, false);

        assert_eq!(
            result,
            Err(DesktopPresenceError::operation_failure(
                "activation-policy operation rejected"
            ))
        );
        assert_eq!(authority.preferences(), (true, false));
    }
}
