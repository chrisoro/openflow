import React from "react";
import { useTranslation } from "react-i18next";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { useSettingsStore } from "../../stores/settingsStore";

interface ShowInDockProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

export const ShowInDock: React.FC<ShowInDockProps> = React.memo(
  ({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const showInDock = useSettingsStore(
      (state) => state.settings?.show_in_dock ?? true,
    );
    const isUpdating = useSettingsStore((state) => state.isUpdatingKey);
    const updateDesktopPresenceSetting = useSettingsStore(
      (state) => state.updateDesktopPresenceSetting,
    );

    return (
      <ToggleSwitch
        checked={showInDock}
        onChange={(enabled) =>
          void updateDesktopPresenceSetting("show_in_dock", enabled)
        }
        isUpdating={isUpdating("show_in_dock")}
        label={t("settings.advanced.showInDock.label")}
        description={t("settings.advanced.showInDock.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
        tooltipPosition="bottom"
      />
    );
  },
);
