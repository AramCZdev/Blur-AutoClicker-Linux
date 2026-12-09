/**
 * Linux alpha feature gates.
 *
 * This fork is Linux-only, but a few upstream surfaces still depend on Windows
 * APIs or on WebKitGTK behaviour that is not stable enough to ship. Keep the
 * switches in one place so the UI and the runtime paths agree on what is off.
 *
 * The test runner builds in Vitest's `test` mode. Gates are inactive there so
 * the underlying upstream logic stays covered; every real build (dev, preview
 * and release) has them active.
 */

import type { Settings } from "./store";

const gatesActive = import.meta.env.MODE !== "test";

/**
 * This fork only ships on Linux, but the Vitest runner (`test` mode) keeps the
 * upstream Windows code paths under test. Real builds take the Linux paths.
 */
export const LINUX_ALPHA_RUNTIME = gatesActive;

const GATES = {
  sounds: true,
  admin: true,
  updates: true,
  processList: true,
  stopZoneDraw: true,
  customThemes: true,
  clickPoints: false,
  platformWarning: true,
} as const;

type GateName = keyof typeof GATES;

const isUnavailable = (gate: GateName, active = gatesActive) =>
  active && GATES[gate];

export const LINUX_ALPHA_SOUNDS_DISABLED = isUnavailable("sounds");

export const LINUX_ALPHA_ADMIN_DISABLED = isUnavailable("admin");

export const LINUX_ALPHA_UPDATES_DISABLED = isUnavailable("updates");

export const LINUX_ALPHA_PROCESS_LIST_DISABLED = isUnavailable("processList");

export const LINUX_ALPHA_STOP_ZONE_DRAW_DISABLED =
  isUnavailable("stopZoneDraw");

export const LINUX_ALPHA_CUSTOM_THEMES_DISABLED = isUnavailable("customThemes");

export const LINUX_ALPHA_CLICK_POINTS_DISABLED = isUnavailable("clickPoints");

export const LINUX_ALPHA_PLATFORM_WARNING = isUnavailable("platformWarning");

export const LINUX_ALPHA_DISABLED_TABS: readonly string[] = [
  ...(LINUX_ALPHA_SOUNDS_DISABLED ? ["sounds"] : []),
  ...(LINUX_ALPHA_PROCESS_LIST_DISABLED ? ["process-list"] : []),
];

export function isLinuxAlphaTabDisabled(tab: string): boolean {
  return LINUX_ALPHA_DISABLED_TABS.includes(tab);
}

/**
 * Forces gated settings into their safe state. Use this on every path that can
 * introduce stored settings (hydration, presets, imports and backend sync) so
 * a disabled feature cannot run just because its old value was persisted.
 *
 * `active` defaults to the build mode but can be passed explicitly by tests.
 */
export function sanitizeLinuxAlphaSettings<T extends object>(
  settings: T,
  active = gatesActive,
): T {
  if (!active) return settings;

  const current = settings as Partial<Settings>;
  const patch: Partial<Settings> = {};

  if (isUnavailable("processList", active) && current.processListEnabled) {
    patch.processListEnabled = false;
  }

  if (isUnavailable("clickPoints", active)) {
    if (current.clickPointsEnabled) patch.clickPointsEnabled = false;
    if (current.clickPoints?.length) patch.clickPoints = [];
    if (current.stopWhenComplete) patch.stopWhenComplete = false;
    if (current.keybindClickPoints) patch.keybindClickPoints = "";
    if (current.keybindToggleClickPoints) {
      patch.keybindToggleClickPoints = "";
    }
    if (current.keybindStopWhenComplete) {
      patch.keybindStopWhenComplete = "";
    }
    if (current.lastPanel === "click-points") patch.lastPanel = "simple";
  }

  if (isUnavailable("customThemes", active) && current.theme === "custom") {
    patch.theme = "dark";
    patch.activeThemeProfileId = "";
  }

  return Object.keys(patch).length > 0
    ? ({ ...settings, ...patch } as T)
    : settings;
}

export const LINUX_ALPHA_UNAVAILABLE_TEXT = {
  sounds:
    "Sounds are disabled in the Linux alpha. WebKitGTK audio playback can wedge the UI; it will return once the audio path is validated.",
  admin:
    "Administrator/elevation features are Windows-only and are not implemented in this Linux build.",
  updates:
    "Auto-update is not configured for this Linux alpha. The upstream signing key and endpoint are not used by this fork.",
  processList:
    "Process List filtering is Windows-only. The Linux alpha cannot identify foreground processes, so a whitelist would silently never trigger.",
  stopZoneDraw:
    "Drawing stop zones on screen is Windows-only. Edit zone coordinates manually for now.",
  customThemes:
    "Custom themes are not available in this Linux alpha yet. Use Dark or Light; the theme editor will return once it is validated.",
  clickPoints:
    "Click Points are not available in this Linux alpha yet. The tab, keybinds and status indicator are disabled until the runtime supports them.",
  stopReason:
    "Stop Reason Alert is not wired up in this Linux alpha. The stop reason still appears in the status bar.",
  strictHotkeys:
    "Strict Hotkey Modifiers is not implemented in the X11 hotkey listener. Extra modifiers are ignored for now.",
  taskSwitcher:
    "Stop on Alt+Tab uses Windows task-switcher detection and cannot trigger on Linux. Use a corner or edge failsafe instead.",
  wayland:
    "This Linux alpha supports X11 and XWayland sessions only. Pure Wayland sessions cannot use global hotkeys or injected input.",
} as const;
