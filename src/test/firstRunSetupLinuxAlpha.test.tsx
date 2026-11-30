import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import FirstRunSetup from "../components/FirstRunSetup";
import { createDefaultSettings } from "../settingsSchema";

vi.mock("../linuxAlpha", () => ({
  LINUX_ALPHA_SOUNDS_DISABLED: true,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async () => {}),
}));

vi.mock("../soundPlayback", () => ({
  playClickerSound: vi.fn(async () => {}),
}));

describe("FirstRunSetup with sounds gated", () => {
  it("starts on the single overlay step and hides sound controls", () => {
    render(
      <FirstRunSetup
        settings={createDefaultSettings("0.0.0")}
        update={vi.fn()}
        onFinish={vi.fn()}
      />,
    );

    expect(
      screen.getByRole("heading", { name: "Overlay" }),
    ).toBeInTheDocument();
    expect(screen.getByText("Step 1 of 1")).toBeInTheDocument();
    expect(
      screen.queryByRole("switch", { name: "Play sounds" }),
    ).not.toBeInTheDocument();
    expect(
      screen.queryByRole("button", { name: "Back" }),
    ).not.toBeInTheDocument();
  });
});
