import React from "react";
import { useTranslation } from "react-i18next";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { useOsType } from "../../hooks/useOsType";
import { useSettings } from "../../hooks/useSettings";
import { useSettingsStore } from "../../stores/settingsStore";

interface ShowTrayIconProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

export const ShowTrayIcon: React.FC<ShowTrayIconProps> = React.memo(
  ({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const osType = useOsType();
    const { getSetting, updateSetting, isUpdating } = useSettings();
    const updateDesktopPresenceSetting = useSettingsStore(
      (state) => state.updateDesktopPresenceSetting,
    );

    const showTrayIcon = getSetting("show_tray_icon") ?? true;

    return (
      <ToggleSwitch
        checked={showTrayIcon}
        onChange={(enabled) =>
          void (osType === "macos"
            ? updateDesktopPresenceSetting("show_tray_icon", enabled)
            : updateSetting("show_tray_icon", enabled))
        }
        isUpdating={isUpdating("show_tray_icon")}
        label={t(
          osType === "macos"
            ? "settings.advanced.showMenuBar.label"
            : "settings.advanced.showTrayIcon.label",
        )}
        description={t(
          osType === "macos"
            ? "settings.advanced.showMenuBar.description"
            : "settings.advanced.showTrayIcon.description",
        )}
        descriptionMode={descriptionMode}
        grouped={grouped}
        tooltipPosition="bottom"
      />
    );
  },
);
