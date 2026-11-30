import { describe, expect, it } from "vitest";
import { sanitizeLinuxAlphaSettings } from "../linuxAlpha";
import { createDefaultSettings } from "../settingsSchema";

describe("sanitizeLinuxAlphaSettings", () => {
  it("leaves settings untouched when gates are inactive", () => {
    const settings = createDefaultSettings("0.0.0");

    expect(sanitizeLinuxAlphaSettings(settings, false)).toBe(settings);
  });

  it("clears gated process-list, click-point, custom-theme and panel state", () => {
    const settings = {
      ...createDefaultSettings("0.0.0"),
      processListEnabled: true,
      processListMode: "whitelist" as const,
      clickPointsEnabled: true,
      clickPoints: [{ id: "point-1", x: 10, y: 20, radius: 12 }],
      stopWhenComplete: true,
      keybindClickPoints: "Digit4",
      keybindToggleClickPoints: "KeyT",
      keybindStopWhenComplete: "KeyS",
      lastPanel: "click-points" as const,
      theme: "custom" as const,
      activeThemeProfileId: "profile-1",
    };

    const sanitized = sanitizeLinuxAlphaSettings(settings, true);

    expect(sanitized.processListEnabled).toBe(false);
    expect(sanitized.clickPointsEnabled).toBe(false);
    expect(sanitized.clickPoints).toEqual([]);
    expect(sanitized.stopWhenComplete).toBe(false);
    expect(sanitized.keybindClickPoints).toBe("");
    expect(sanitized.keybindToggleClickPoints).toBe("");
    expect(sanitized.keybindStopWhenComplete).toBe("");
    expect(sanitized.lastPanel).toBe("simple");
    expect(sanitized.theme).toBe("dark");
    expect(sanitized.activeThemeProfileId).toBe("");
    expect(settings.processListEnabled).toBe(true);
  });

  it("returns the same object when nothing needs sanitizing", () => {
    const settings = {
      ...createDefaultSettings("0.0.0"),
      keybindClickPoints: "",
    };

    expect(sanitizeLinuxAlphaSettings(settings, true)).toBe(settings);
  });
});
