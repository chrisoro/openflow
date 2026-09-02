import { describe, expect, mock, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { act, create } from "react-test-renderer";
import {
  commands,
  type AppSettings as Settings,
  type Result,
} from "../../bindings";
import type { OSType } from "../../lib/utils/keyboard";
import { useSettingsStore } from "../../stores/settingsStore";

import { getDesktopPresenceGroupAttributes } from "./desktopPresenceView";

let currentOsType: OSType = "macos";
mock.module("../../hooks/useOsType", () => ({
  useOsType: () => currentOsType,
}));

const { DesktopPresenceFeedback, DesktopPresenceSettings } = await import(
  "./DesktopPresenceSettings"
);

// React's server renderer selects its browser bundle under Bun. A minimal
// window object is sufficient for static markup tests and no DOM is needed.
(globalThis as unknown as { window: Record<string, unknown> }).window = {};

describe("DesktopPresenceSettings feedback", () => {
  test("associates invalid guidance with an announced settings group", () => {
    const group = getDesktopPresenceGroupAttributes(true);
    const markup = renderToStaticMarkup(
      <DesktopPresenceFeedback feedbackKind="invalidCombination" />,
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
    expect(markup.includes('data-feedback-kind="invalidCombination"')).toEqual(
      true,
    );
  });

  test("keeps operation failures distinguishable at the same feedback location", () => {
    const group = getDesktopPresenceGroupAttributes(true);
    const markup = renderToStaticMarkup(
      <DesktopPresenceFeedback feedbackKind="operationFailure" />,
    );

    expect(group.ariaDescribedBy).toEqual("desktop-presence-feedback");
    expect(markup.includes('data-feedback-kind="operationFailure"')).toEqual(
      true,
    );
  });

  test("omits the feedback description when no error is present", () => {
    expect(getDesktopPresenceGroupAttributes(false).ariaDescribedBy).toEqual(
      undefined,
    );
  });
});

describe("DesktopPresenceSettings group", () => {
  const setPresenceState = (
    showMenuBar: boolean,
    showDock: boolean,
    isUpdating: Record<string, boolean> = {},
  ) => {
    useSettingsStore.setState({
      settings: {
        show_tray_icon: showMenuBar,
        show_in_dock: showDock,
      } as Settings,
      isLoading: false,
      isUpdating,
      desktopPresenceError: null,
    });
  };

  test("renders macOS controls in menu-bar then Dock order", () => {
    currentOsType = "macos";
    setPresenceState(true, false);

    const markup = renderToStaticMarkup(<DesktopPresenceSettings />);
    const menuBarIndex = markup.indexOf(
      'data-desktop-presence-control="menuBar"',
    );
    const dockIndex = markup.indexOf('data-desktop-presence-control="dock"');

    expect(menuBarIndex).toBeGreaterThan(-1);
    expect(dockIndex).toBeGreaterThan(menuBarIndex);
    expect((markup.match(/type="checkbox"/g) ?? []).length).toEqual(2);
  });

  test("keeps Windows and Linux on the existing tray-only rendering", () => {
    for (const osType of ["windows", "linux"] as const) {
      currentOsType = osType;
      setPresenceState(true, true);

      const markup = renderToStaticMarkup(<DesktopPresenceSettings />);

      expect(markup.includes('data-desktop-presence-control="tray"')).toEqual(
        true,
      );
      expect(markup.includes('data-desktop-presence-control="dock"')).toEqual(
        false,
      );
      expect((markup.match(/type="checkbox"/g) ?? []).length).toEqual(1);
    }
  });

  test("disables only the control whose update is pending", () => {
    currentOsType = "macos";
    setPresenceState(true, true, { show_in_dock: true });

    const renderer = create(<DesktopPresenceSettings />);
    const inputs = renderer.root.findAllByType("input");

    expect(inputs[0].props.disabled).toEqual(false);
    expect(inputs[1].props.disabled).toEqual(true);

    act(() => renderer.unmount());
  });

  test("submits a valid control change as one complete preference pair", async () => {
    currentOsType = "macos";
    setPresenceState(true, false);
    const defaultChange = commands.changeDesktopPresenceSettings;
    const calls: Array<[boolean, boolean]> = [];
    commands.changeDesktopPresenceSettings = async (showMenuBar, showDock) => {
      calls.push([showMenuBar, showDock]);
      return { status: "ok", data: null };
    };

    const renderer = create(<DesktopPresenceSettings />);
    const inputs = renderer.root.findAllByType("input");

    await act(async () => {
      inputs[1].props.onChange({ target: { checked: true } });
      await Promise.resolve();
    });

    expect(calls).toEqual([[true, true]]);
    expect(useSettingsStore.getState().settings?.show_in_dock).toEqual(true);
    act(() => renderer.unmount());
    commands.changeDesktopPresenceSettings = defaultChange;
  });

  test("disables Dock and shows a spinner while its update is pending", async () => {
    currentOsType = "macos";
    setPresenceState(true, false);
    const defaultChange = commands.changeDesktopPresenceSettings;
    let releaseChange!: () => void;
    const pendingChange = new Promise<{ status: "ok"; data: null }>(
      (resolve) => {
        releaseChange = () => resolve({ status: "ok", data: null });
      },
    );
    commands.changeDesktopPresenceSettings = async () => pendingChange;

    const renderer = create(<DesktopPresenceSettings />);
    const inputs = renderer.root.findAllByType("input");

    await act(async () => {
      inputs[1].props.onChange({ target: { checked: true } });
      await Promise.resolve();
    });

    expect(useSettingsStore.getState().isUpdating.show_in_dock).toEqual(true);
    expect(renderer.root.findAllByType("input")[1].props.disabled).toEqual(
      true,
    );
    expect(
      renderer.root.findAll(
        (node) =>
          typeof node.props.className === "string" &&
          node.props.className.includes("animate-spin"),
      ),
    ).toHaveLength(1);

    await act(async () => {
      releaseChange();
      await pendingChange;
    });

    expect(useSettingsStore.getState().isUpdating.show_in_dock).toEqual(false);
    expect(renderer.root.findAllByType("input")[1].props.disabled).toEqual(
      false,
    );
    expect(
      renderer.root.findAll(
        (node) =>
          typeof node.props.className === "string" &&
          node.props.className.includes("animate-spin"),
      ),
    ).toHaveLength(0);

    act(() => renderer.unmount());
    commands.changeDesktopPresenceSettings = defaultChange;
  });

  test("keeps both rendered values unchanged after an invalid request", async () => {
    currentOsType = "macos";
    setPresenceState(true, false);
    const defaultChange = commands.changeDesktopPresenceSettings;
    const defaultGet = commands.getAppSettings;
    commands.changeDesktopPresenceSettings = async () => ({
      status: "error",
      error: {
        kind: "invalidCombination",
        message: "invalid desktop presence combination",
      },
    });
    commands.getAppSettings = async (): Promise<Result<Settings, string>> => ({
      status: "ok",
      data: {
        show_tray_icon: true,
        show_in_dock: false,
      } as Settings,
    });

    const renderer = create(<DesktopPresenceSettings />);
    const inputs = renderer.root.findAllByType("input");

    await act(async () => {
      inputs[0].props.onChange({ target: { checked: false } });
      await Promise.resolve();
    });

    const updatedInputs = renderer.root.findAllByType("input");
    expect(updatedInputs.map((input) => input.props.checked)).toEqual([
      true,
      false,
    ]);
    expect(useSettingsStore.getState().desktopPresenceError).toEqual(
      "invalidCombination",
    );
    act(() => renderer.unmount());
    commands.changeDesktopPresenceSettings = defaultChange;
    commands.getAppSettings = defaultGet;
  });

  test("clears group feedback when leaving the settings view", () => {
    currentOsType = "macos";
    setPresenceState(true, true);
    useSettingsStore.setState({ desktopPresenceError: "operationFailure" });

    const renderer = create(<DesktopPresenceSettings />);
    expect(useSettingsStore.getState().desktopPresenceError).toEqual(
      "operationFailure",
    );

    act(() => renderer.unmount());

    expect(useSettingsStore.getState().desktopPresenceError).toEqual(null);
  });
});
