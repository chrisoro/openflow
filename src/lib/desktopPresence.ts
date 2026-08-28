import type {
  DesktopPresenceError,
  DesktopPresenceErrorKind,
} from "@/bindings";

export interface DesktopPresencePreferences {
  show_menu_bar: boolean;
  show_in_dock: boolean;
}

export type DesktopPresencePreferenceKey = "show_tray_icon" | "show_in_dock";

export type DesktopPresenceFeedbackKind = DesktopPresenceErrorKind;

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

export function desktopPresenceErrorKind(
  error: DesktopPresenceError,
): DesktopPresenceFeedbackKind {
  return error.kind;
}
