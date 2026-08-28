import React, { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { useOsType } from "../../hooks/useOsType";
import { useSettingsStore } from "../../stores/settingsStore";
import { Alert } from "../ui/Alert";
import { ShowInDock } from "./ShowInDock";
import { ShowTrayIcon } from "./ShowTrayIcon";
import {
  classifyDesktopPresenceError,
  getDesktopPresenceGroupAttributes,
  resolveDesktopPresenceView,
  type DesktopPresenceControl,
} from "./desktopPresenceView";

interface DesktopPresenceSettingsProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

export interface DesktopPresenceFeedbackProps {
  error: string;
}

export const DesktopPresenceFeedback: React.FC<
  DesktopPresenceFeedbackProps
> = ({ error }) => {
  const { t } = useTranslation();
  const feedbackKind = classifyDesktopPresenceError(error);

  return (
    <div
      id="desktop-presence-feedback"
      role="alert"
      aria-live="assertive"
      aria-atomic="true"
      data-feedback-kind={feedbackKind}
      className="px-4 pb-2"
    >
      <Alert variant="error" contained>
        {feedbackKind === "invalid-combination"
          ? t("settings.advanced.desktopPresence.invalidCombination")
          : t("settings.advanced.desktopPresence.operationError", {
              error,
            })}
      </Alert>
    </div>
  );
};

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

  useEffect(() => {
    return () => clearError();
  }, [clearError]);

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

  const groupAttributes = getDesktopPresenceGroupAttributes(error);

  return (
    <div
      role={groupAttributes.role}
      aria-label={t(groupAttributes.ariaLabelKey)}
      aria-describedby={groupAttributes.ariaDescribedBy}
    >
      {controls}
      {error && <DesktopPresenceFeedback error={error} />}
    </div>
  );
};
