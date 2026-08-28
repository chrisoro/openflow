import React, { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { useOsType } from "../../hooks/useOsType";
import { useSettingsStore } from "../../stores/settingsStore";
import { Alert } from "../ui/Alert";
import { ShowInDock } from "./ShowInDock";
import { ShowTrayIcon } from "./ShowTrayIcon";
import type { DesktopPresenceFeedbackKind } from "../../lib/desktopPresence";
import {
  getDesktopPresenceGroupAttributes,
  resolveDesktopPresenceView,
  type DesktopPresenceControl,
} from "./desktopPresenceView";

interface DesktopPresenceSettingsProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

export interface DesktopPresenceFeedbackProps {
  feedbackKind: DesktopPresenceFeedbackKind;
}

export const DesktopPresenceFeedback: React.FC<
  DesktopPresenceFeedbackProps
> = ({ feedbackKind }) => {
  const { t } = useTranslation();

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
        {feedbackKind === "invalidCombination"
          ? t("settings.advanced.desktopPresence.invalidCombination")
          : t("settings.advanced.desktopPresence.operationError")}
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
  const feedbackKind = useSettingsStore((state) => state.desktopPresenceError);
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
          <div key={control} data-desktop-presence-control={control}>
            <ShowTrayIcon descriptionMode={descriptionMode} grouped={grouped} />
          </div>
        );
      case "dock":
        return (
          <div key={control} data-desktop-presence-control={control}>
            <ShowInDock descriptionMode={descriptionMode} grouped={grouped} />
          </div>
        );
      case "tray":
        return (
          <div key={control} data-desktop-presence-control={control}>
            <ShowTrayIcon descriptionMode={descriptionMode} grouped={grouped} />
          </div>
        );
    }
  });

  if (!view.controls.includes("dock")) {
    return <>{controls}</>;
  }

  const groupAttributes = getDesktopPresenceGroupAttributes(
    feedbackKind !== null,
  );

  return (
    <div
      role={groupAttributes.role}
      aria-label={t(groupAttributes.ariaLabelKey)}
      aria-describedby={groupAttributes.ariaDescribedBy}
    >
      {controls}
      {feedbackKind && <DesktopPresenceFeedback feedbackKind={feedbackKind} />}
    </div>
  );
};
