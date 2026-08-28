import { describe, expect, test } from "bun:test";
import { resolveDesktopPresenceView } from "./desktopPresenceView";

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
});
