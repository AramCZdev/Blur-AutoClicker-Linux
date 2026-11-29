import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import UnavailableReason from "../components/UnavailableReason";

describe("UnavailableReason", () => {
  it("shows the explanation above the settings panel while hovered", async () => {
    const { container } = render(
      <UnavailableReason reason="Disabled in this alpha">
        <button type="button">Disabled</button>
      </UnavailableReason>,
    );

    const trigger = screen.getByRole("button", { name: "Disabled" });
    expect(screen.queryByRole("tooltip")).toBeNull();

    await userEvent.hover(trigger);

    const tooltip = await screen.findByRole("tooltip");
    expect(tooltip).toHaveTextContent("Disabled in this alpha");
    expect(tooltip.parentElement).toBe(document.body);
    expect(container).not.toContainElement(tooltip);
    expect(tooltip).toHaveAttribute("data-ready", "true");

    await userEvent.unhover(trigger);
    expect(screen.queryByRole("tooltip")).toBeNull();
  });
});
