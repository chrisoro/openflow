import type { OSType } from "../../lib/utils/keyboard";

export type DesktopPresenceControl = "menuBar" | "dock" | "tray";

export interface DesktopPresenceViewModel {
  controls: readonly DesktopPresenceControl[];
}

export const DESKTOP_PRESENCE_FEEDBACK_ID = "desktop-presence-feedback";

export interface DesktopPresenceGroupAttributes {
  role: "group";
  ariaLabelKey: "settings.advanced.groups.app";
  ariaDescribedBy?: string;
}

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

export function getDesktopPresenceGroupAttributes(
  hasError: boolean,
): DesktopPresenceGroupAttributes {
  return {
    role: "group",
    ariaLabelKey: "settings.advanced.groups.app",
    ariaDescribedBy: hasError ? DESKTOP_PRESENCE_FEEDBACK_ID : undefined,
  };
}
