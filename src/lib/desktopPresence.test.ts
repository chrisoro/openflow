import { describe, expect, test } from "bun:test";
import {
  desktopPresenceErrorKind,
  updateDesktopPresencePreferences,
} from "./desktopPresence";

describe("desktop presence domain", () => {
  test("classifies backend failures by their stable error kind", () => {
    expect(
      desktopPresenceErrorKind({
        kind: "invalidCombination",
        message: "diagnostic detail",
      }),
    ).toEqual("invalidCombination");
    expect(
      desktopPresenceErrorKind({
        kind: "operationFailure",
        message: "diagnostic detail",
      }),
    ).toEqual("operationFailure");
  });

  test("builds a complete pair without UI concerns", () => {
    expect(
      updateDesktopPresencePreferences(
        { show_menu_bar: true, show_in_dock: false },
        "show_in_dock",
        true,
      ),
    ).toEqual({ show_menu_bar: true, show_in_dock: true });
  });
});
