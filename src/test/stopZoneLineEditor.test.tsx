import { useCallback, useState } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import StopZonesSection from "../components/panels/zones/sections/StopZonesSection";
import {
  lineToZone,
  zoneToLine,
} from "../components/panels/zones/sections/stopZoneLine";
import { createDefaultSettings, type Settings } from "../settingsSchema";
import { installBrowserGlobals, tauri } from "./tauriHarness";

vi.mock(
  "@tauri-apps/api/core",
  async () => (await import("./tauriHarness")).coreModule,
);

vi.mock(
  "@tauri-apps/api/event",
  async () => (await import("./tauriHarness")).eventModule,
);

function settingsWithZone(): Settings {
  return {
    ...createDefaultSettings("0.0.0"),
    stopZonesEnabled: true,
    stopZones: [
      {
        id: "zone-1",
        x: 10,
        y: 20,
        width: 11,
        height: 21,
        action: "stop",
      },
    ],
  };
}

function SectionHarness() {
  const [settings, setSettings] = useState<Settings>(settingsWithZone);
  const update = useCallback((patch: Partial<Settings>) => {
    setSettings((current) => ({ ...current, ...patch }));
  }, []);

  return (
    <StopZonesSection settings={settings} update={update} showInfo={false} />
  );
}

beforeEach(() => {
  tauri.reset();
  installBrowserGlobals();
});

describe("stop zone line editor", () => {
  it("shows the stored rectangle as two endpoints", () => {
    render(<SectionHarness />);

    expect(screen.getByLabelText("X1")).toHaveValue("10");
    expect(screen.getByLabelText("Y1")).toHaveValue("20");
    expect(screen.getByLabelText("X2")).toHaveValue("20");
    expect(screen.getByLabelText("Y2")).toHaveValue("40");
    expect(screen.queryByLabelText("W")).not.toBeInTheDocument();
    expect(screen.queryByLabelText("H")).not.toBeInTheDocument();
  });

  it("draws a line preview inside the editor row", () => {
    const { container } = render(<SectionHarness />);

    const line = container.querySelector(".adv-zone-line line");
    expect(line).not.toBeNull();
    expect(line?.getAttribute("x1")).not.toBe(line?.getAttribute("x2"));
  });

  it("opens documentation from the editor", async () => {
    render(<SectionHarness />);
    const user = userEvent.setup();

    await user.click(screen.getByRole("button", { name: "Docs" }));

    expect(
      screen.getByRole("region", { name: "Stop zone documentation" }),
    ).toHaveTextContent("Editor only");
    expect(screen.getByRole("button", { name: "Hide Docs" })).toHaveAttribute(
      "aria-expanded",
      "true",
    );
  });

  it("round-trips endpoints through the stored rectangle", () => {
    const zone = {
      id: "zone-1",
      x: -40,
      y: 15,
      width: 9,
      height: 6,
      action: "stop" as const,
    };

    expect(zoneToLine(zone)).toEqual({
      x1: -40,
      y1: 15,
      x2: -32,
      y2: 20,
    });

    expect(lineToZone({ x1: -32, y1: 20, x2: -40, y2: 15 })).toEqual({
      x: -40,
      y: 15,
      width: 9,
      height: 6,
    });
  });
});
