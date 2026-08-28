import type { OSType } from "../../lib/utils/keyboard";

export type DesktopPresenceControl = "menuBar" | "dock" | "tray";

export interface DesktopPresenceViewModel {
  controls: readonly DesktopPresenceControl[];
}

export interface DesktopPresencePreferences {
  show_menu_bar: boolean;
  show_in_dock: boolean;
}

export type DesktopPresencePreferenceKey = "show_tray_icon" | "show_in_dock";

export const DESKTOP_PRESENCE_FEEDBACK_ID = "desktop-presence-feedback";

export interface DesktopPresenceGroupAttributes {
  role: "group";
  ariaLabelKey: "settings.advanced.groups.app";
  ariaDescribedBy?: string;
}

export const INVALID_DESKTOP_PRESENCE_ERROR =
  "OpenFlow must remain available from either the menu bar or Dock. Turn on the other option first.";

export type DesktopPresenceFeedbackKind =
  | "invalid-combination"
  | "operation-failure";

/**
 * Resolve the platform-specific controls shown in Advanced → App.
 *
 * The control order is part of the settings contract: macOS presents the
 * menu-bar preference before the Dock preference, while other platforms keep
 * the existing tray control and wording.
 */
export function resolveDesktopPresenceView(
  osType: OSType,
): DesktopPresenceViewModel {
  return {
    controls: osType === "macos" ? ["menuBar", "dock"] : ["tray"],
  };
}

/** Build the complete requested pair from one control's next value. */
export function updateDesktopPresencePreferences(
  current: DesktopPresencePreferences,
  key: DesktopPresencePreferenceKey,
  value: boolean,
): DesktopPresencePreferences {
  return key === "show_tray_icon"
    ? { show_menu_bar: value, show_in_dock: current.show_in_dock }
    : { show_menu_bar: current.show_menu_bar, show_in_dock: value };
}

export function classifyDesktopPresenceError(
  error: string,
): DesktopPresenceFeedbackKind {
  return error === INVALID_DESKTOP_PRESENCE_ERROR
    ? "invalid-combination"
    : "operation-failure";
}

export function getDesktopPresenceGroupAttributes(
  error: string | null,
): DesktopPresenceGroupAttributes {
  return {
    role: "group",
    ariaLabelKey: "settings.advanced.groups.app",
    ariaDescribedBy: error ? DESKTOP_PRESENCE_FEEDBACK_ID : undefined,
  };
}
