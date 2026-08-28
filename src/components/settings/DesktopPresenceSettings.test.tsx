import { describe, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";

import {
  INVALID_DESKTOP_PRESENCE_ERROR,
  getDesktopPresenceGroupAttributes,
} from "./desktopPresenceView";

const { DesktopPresenceFeedback } = await import("./DesktopPresenceSettings");

// React's server renderer selects its browser bundle under Bun. A minimal
// window object is sufficient for static markup tests and no DOM is needed.
(globalThis as unknown as { window: Record<string, unknown> }).window = {};

describe("DesktopPresenceSettings feedback", () => {
  test("associates invalid guidance with an announced settings group", () => {
    const group = getDesktopPresenceGroupAttributes(
      INVALID_DESKTOP_PRESENCE_ERROR,
    );
    const markup = renderToStaticMarkup(
      <DesktopPresenceFeedback error={INVALID_DESKTOP_PRESENCE_ERROR} />,
    );

    expect(group).toEqual({
      role: "group",
      ariaLabelKey: "settings.advanced.groups.app",
      ariaDescribedBy: "desktop-presence-feedback",
    });
    expect(markup.includes('id="desktop-presence-feedback"')).toEqual(true);
    expect(markup.includes('role="alert"')).toEqual(true);
    expect(markup.includes('aria-live="assertive"')).toEqual(true);
    expect(markup.includes('aria-atomic="true"')).toEqual(true);
    expect(markup.includes('data-feedback-kind="invalid-combination"')).toEqual(
      true,
    );
  });

  test("keeps operation failures distinguishable at the same feedback location", () => {
    const group = getDesktopPresenceGroupAttributes(
      "activation-policy operation rejected",
    );
    const markup = renderToStaticMarkup(
      <DesktopPresenceFeedback error="activation-policy operation rejected" />,
    );

    expect(group.ariaDescribedBy).toEqual("desktop-presence-feedback");
    expect(markup.includes('data-feedback-kind="operation-failure"')).toEqual(
      true,
    );
  });

  test("omits the feedback description when no error is present", () => {
    expect(getDesktopPresenceGroupAttributes(null).ariaDescribedBy).toEqual(
      undefined,
    );
  });
});
