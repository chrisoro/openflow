import { describe, expect, test } from "bun:test";
import {
  classifyDesktopPresenceError,
  resolveDesktopPresenceView,
  updateDesktopPresencePreferences,
} from "./desktopPresenceView";

describe("resolveDesktopPresenceView", () => {
  test("orders macOS controls as menu bar then Dock", () => {
    expect(resolveDesktopPresenceView("macos")).toEqual({
      controls: ["menuBar", "dock"],
    });
  });

  test("Windows keeps only the existing tray control", () => {
    expect(resolveDesktopPresenceView("windows")).toEqual({
      controls: ["tray"],
    });
  });

  test("Linux keeps only the existing tray control", () => {
    expect(resolveDesktopPresenceView("linux")).toEqual({
      controls: ["tray"],
    });
  });

  test("builds a complete pair when either macOS control changes", () => {
    expect(
      updateDesktopPresencePreferences(
        { show_menu_bar: true, show_in_dock: false },
        "show_in_dock",
        true,
      ),
    ).toEqual({ show_menu_bar: true, show_in_dock: true });

    expect(
      updateDesktopPresencePreferences(
        { show_menu_bar: true, show_in_dock: false },
        "show_tray_icon",
        false,
      ),
    ).toEqual({ show_menu_bar: false, show_in_dock: false });
  });

  test("distinguishes invalid combinations from platform failures", () => {
    expect(
      classifyDesktopPresenceError(
        "OpenFlow must remain available from either the menu bar or Dock. Turn on the other option first.",
      ),
    ).toEqual("invalid-combination");
    expect(
      classifyDesktopPresenceError("activation-policy operation rejected"),
    ).toEqual("operation-failure");
  });
});
