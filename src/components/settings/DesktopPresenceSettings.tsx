import React, { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { useOsType } from "../../hooks/useOsType";
import { useSettingsStore } from "../../stores/settingsStore";
import { Alert } from "../ui/Alert";
import { ShowInDock } from "./ShowInDock";
import { ShowTrayIcon } from "./ShowTrayIcon";
import {
  resolveDesktopPresenceView,
  type DesktopPresenceControl,
} from "./desktopPresenceView";

interface DesktopPresenceSettingsProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

const INVALID_DESKTOP_PRESENCE_ERROR =
  "OpenFlow must remain available from either the menu bar or Dock. Turn on the other option first.";

export const DesktopPresenceSettings: React.FC<
  DesktopPresenceSettingsProps
> = ({ descriptionMode = "tooltip", grouped = false }) => {
  const { t } = useTranslation();
  const osType = useOsType();
  const view = resolveDesktopPresenceView(osType);
  const error = useSettingsStore((state) => state.desktopPresenceError);
  const clearError = useSettingsStore(
    (state) => state.clearDesktopPresenceError,
  );

  useEffect(() => clearError, [clearError]);

  const controls = view.controls.map((control: DesktopPresenceControl) => {
    switch (control) {
      case "menuBar":
        return (
          <ShowTrayIcon
            key={control}
            descriptionMode={descriptionMode}
            grouped={grouped}
          />
        );
      case "dock":
        return (
          <ShowInDock
            key={control}
            descriptionMode={descriptionMode}
            grouped={grouped}
          />
        );
      case "tray":
        return (
          <ShowTrayIcon
            key={control}
            descriptionMode={descriptionMode}
            grouped={grouped}
          />
        );
    }
  });

  if (!view.controls.includes("dock")) {
    return <>{controls}</>;
  }

  return (
    <>
      {controls}
      {error && (
        <div role="alert" aria-live="assertive" className="px-4 pb-2">
          <Alert variant="error" contained>
            {error === INVALID_DESKTOP_PRESENCE_ERROR
              ? t("settings.advanced.desktopPresence.invalidCombination")
              : t("settings.advanced.desktopPresence.operationError", {
                  error,
                })}
          </Alert>
        </div>
      )}
    </>
  );
};
