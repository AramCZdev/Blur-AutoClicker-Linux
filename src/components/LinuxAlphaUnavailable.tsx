import type { ReactNode } from "react";
import UnavailableReason from "./UnavailableReason";
import "./LinuxAlphaUnavailable.css";

interface Props {
  reason: string;
  children: ReactNode;
  className?: string;
  label?: string;
}

/**
 * Wraps a control or section that is intentionally unavailable in the Linux
 * alpha. The content stays visible but is non-interactive and carries a badge
 * explaining why it is off.
 */
export default function LinuxAlphaUnavailable({
  reason,
  children,
  className,
  label = "Not in Linux alpha",
}: Props) {
  return (
    <UnavailableReason
      reason={reason}
      className={`linux-alpha-unavailable ${className ?? ""}`.trim()}
    >
      <div className="linux-alpha-unavailable-content" inert>
        {children}
      </div>
      <div className="linux-alpha-unavailable-overlay" aria-hidden="true">
        <span className="linux-alpha-unavailable-label">{label}</span>
      </div>
    </UnavailableReason>
  );
}

/** Standalone notice for a whole section that must not mount on Linux. */
export function LinuxAlphaNotice({ reason }: { reason: string }) {
  return (
    <div className="linux-alpha-notice" role="note">
      <span className="linux-alpha-notice-label">Not in Linux alpha</span>
      <span className="linux-alpha-notice-reason">{reason}</span>
    </div>
  );
}
