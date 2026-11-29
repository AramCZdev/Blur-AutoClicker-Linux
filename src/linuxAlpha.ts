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

const gatesActive = import.meta.env.MODE !== "test";

export const LINUX_ALPHA_SOUNDS_DISABLED = gatesActive;

export const LINUX_ALPHA_ADMIN_DISABLED = gatesActive;

export const LINUX_ALPHA_UPDATES_DISABLED = gatesActive;

export const LINUX_ALPHA_PROCESS_LIST_DISABLED = gatesActive;

export const LINUX_ALPHA_STOP_ZONE_DRAW_DISABLED = gatesActive;

export const LINUX_ALPHA_CUSTOM_THEMES_DISABLED = gatesActive;

export const LINUX_ALPHA_CLICK_POINTS_DISABLED = gatesActive;

export const LINUX_ALPHA_PLATFORM_WARNING = gatesActive;

export const LINUX_ALPHA_DISABLED_TABS: readonly string[] = gatesActive
  ? ["sounds", "process-list"]
  : [];

export function isLinuxAlphaTabDisabled(tab: string): boolean {
  return LINUX_ALPHA_DISABLED_TABS.includes(tab);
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
  wayland:
    "This Linux alpha supports X11 and XWayland sessions only. Pure Wayland sessions cannot use global hotkeys or injected input.",
} as const;
