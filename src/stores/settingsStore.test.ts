import { describe, expect, test } from "bun:test";
import {
  commands,
  type AppSettings as Settings,
  type DesktopPresenceError,
  type Result,
} from "../bindings";
import { desktopPresenceErrorKind } from "../lib/desktopPresence";
import { useSettingsStore } from "./settingsStore";

const invalidCombinationError = {
  kind: "invalidCombination",
  message: "invalid desktop presence combination",
} as const;

const operationFailureError = {
  kind: "operationFailure",
  message: "activation-policy operation rejected",
} as const;

const makeSettings = (showMenuBar: boolean, showDock: boolean): Settings =>
  ({
    show_tray_icon: showMenuBar,
    show_in_dock: showDock,
  }) as Settings;

describe("desktop presence store updates", () => {
  const defaultChange = commands.changeDesktopPresenceSettings;
  const defaultGet = commands.getAppSettings;

  const resetTestState = () => {
    commands.changeDesktopPresenceSettings = defaultChange;
    commands.getAppSettings = defaultGet;
    useSettingsStore.setState({
      settings: makeSettings(true, false),
      defaultSettings: makeSettings(true, true),
      desktopPresenceError: null,
      isUpdating: {},
    });
  };

  test("retains both controls and reports invalid-combination feedback", async () => {
    resetTestState();
    const calls: Array<[boolean, boolean]> = [];
    commands.changeDesktopPresenceSettings = async (showMenuBar, showDock) => {
      calls.push([showMenuBar, showDock]);
      return { status: "error", error: invalidCombinationError };
    };
    commands.getAppSettings = async (): Promise<Result<Settings, string>> => ({
      status: "ok",
      data: makeSettings(true, false),
    });

    await useSettingsStore
      .getState()
      .updateDesktopPresenceSetting("show_tray_icon", false);

    expect(calls).toEqual([[false, false]]);
    const settings = useSettingsStore.getState().settings;
    expect(settings?.show_tray_icon).toEqual(true);
    expect(settings?.show_in_dock).toEqual(false);
    expect(useSettingsStore.getState().desktopPresenceError).toEqual(
      "invalidCombination",
    );
  });

  test("keeps a valid requested pair after an operation failure", async () => {
    resetTestState();
    commands.changeDesktopPresenceSettings = async () => ({
      status: "error",
      error: operationFailureError,
    });
    commands.getAppSettings = async (): Promise<Result<Settings, string>> => ({
      status: "ok",
      data: makeSettings(true, true),
    });

    await useSettingsStore
      .getState()
      .updateDesktopPresenceSetting("show_in_dock", true);

    const settings = useSettingsStore.getState().settings;
    expect(settings?.show_tray_icon).toEqual(true);
    expect(settings?.show_in_dock).toEqual(true);
    expect(useSettingsStore.getState().desktopPresenceError).toEqual(
      "operationFailure",
    );
    expect(desktopPresenceErrorKind(operationFailureError)).toEqual(
      "operationFailure",
    );
  });

  test("clears feedback after a successful update", async () => {
    resetTestState();
    useSettingsStore.setState({ desktopPresenceError: "operationFailure" });
    commands.changeDesktopPresenceSettings = async () => ({
      status: "ok",
      data: null,
    });

    await useSettingsStore
      .getState()
      .updateDesktopPresenceSetting("show_in_dock", true);

    expect(useSettingsStore.getState().desktopPresenceError).toEqual(null);
  });

  test("resets the menu bar preference to its enabled default through the pair command", async () => {
    resetTestState();
    useSettingsStore.setState({ settings: makeSettings(false, true) });
    const calls: Array<[boolean, boolean]> = [];
    commands.changeDesktopPresenceSettings = async (showMenuBar, showDock) => {
      calls.push([showMenuBar, showDock]);
      return { status: "ok", data: null };
    };

    await useSettingsStore.getState().resetSetting("show_tray_icon");

    expect(calls).toEqual([[true, true]]);
    expect(useSettingsStore.getState().settings?.show_tray_icon).toEqual(true);
    expect(useSettingsStore.getState().settings?.show_in_dock).toEqual(true);
  });

  test("resets the Dock preference to its enabled default through the pair command", async () => {
    resetTestState();
    const calls: Array<[boolean, boolean]> = [];
    commands.changeDesktopPresenceSettings = async (showMenuBar, showDock) => {
      calls.push([showMenuBar, showDock]);
      return { status: "ok", data: null };
    };

    await useSettingsStore.getState().resetSetting("show_in_dock");

    expect(calls).toEqual([[true, true]]);
    expect(useSettingsStore.getState().settings?.show_tray_icon).toEqual(true);
    expect(useSettingsStore.getState().settings?.show_in_dock).toEqual(true);
  });

  test("a full reset restores both presence defaults in one transaction", async () => {
    resetTestState();
    useSettingsStore.setState({ settings: makeSettings(true, false) });
    const calls: Array<[boolean, boolean]> = [];
    commands.changeDesktopPresenceSettings = async (showMenuBar, showDock) => {
      calls.push([showMenuBar, showDock]);
      return { status: "ok", data: null };
    };

    await useSettingsStore.getState().resetDesktopPresenceSettings();

    expect(calls).toEqual([[true, true]]);
    expect(useSettingsStore.getState().settings?.show_tray_icon).toEqual(true);
    expect(useSettingsStore.getState().settings?.show_in_dock).toEqual(true);
  });

  test("a full reset marks both controls pending until reconciliation completes", async () => {
    resetTestState();
    let releaseReset!: (result: Result<null, DesktopPresenceError>) => void;
    commands.changeDesktopPresenceSettings = () =>
      new Promise((resolve) => {
        releaseReset = resolve;
      });

    const reset = useSettingsStore.getState().resetDesktopPresenceSettings();
    await Promise.resolve();

    expect(useSettingsStore.getState().isUpdating.show_tray_icon).toEqual(true);
    expect(useSettingsStore.getState().isUpdating.show_in_dock).toEqual(true);

    releaseReset({ status: "ok", data: null });
    await reset;

    expect(useSettingsStore.getState().isUpdating.show_tray_icon).toEqual(
      false,
    );
    expect(useSettingsStore.getState().isUpdating.show_in_dock).toEqual(false);
  });

  test("serializes rapid pair updates in requested order", async () => {
    resetTestState();
    useSettingsStore.setState({ settings: makeSettings(true, true) });
    let releaseFirst!: (result: Result<null, DesktopPresenceError>) => void;
    const firstRequest = new Promise<Result<null, DesktopPresenceError>>(
      (resolve) => {
        releaseFirst = resolve;
      },
    );
    const calls: Array<[boolean, boolean]> = [];
    commands.changeDesktopPresenceSettings = async (showMenuBar, showDock) => {
      calls.push([showMenuBar, showDock]);
      if (calls.length === 1) return firstRequest;
      return { status: "ok", data: null };
    };

    const first = useSettingsStore
      .getState()
      .updateDesktopPresenceSetting("show_tray_icon", false);
    const second = useSettingsStore
      .getState()
      .updateDesktopPresenceSetting("show_tray_icon", true);

    await Promise.resolve();
    expect(calls).toEqual([[false, true]]);

    releaseFirst({ status: "ok", data: null });
    await Promise.all([first, second]);

    expect(calls).toEqual([
      [false, true],
      [true, true],
    ]);
    const settings = useSettingsStore.getState().settings;
    expect(settings?.show_tray_icon).toEqual(true);
    expect(settings?.show_in_dock).toEqual(true);
  });
});
