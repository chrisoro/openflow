import type { OSType } from "../../lib/utils/keyboard";

export type DesktopPresenceControl = "menuBar" | "dock" | "tray";

export interface DesktopPresenceViewModel {
  controls: readonly DesktopPresenceControl[];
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
