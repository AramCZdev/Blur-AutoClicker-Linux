import {
  useEffectEvent,
  useLayoutEffect,
  useRef,
  useState,
  type CSSProperties,
  type ReactNode,
} from "react";
import { createPortal } from "react-dom";
import "./UnavailableReason.css";

interface Props {
  reason?: string | null;
  children: ReactNode;
  className?: string;
}

interface TooltipPosition {
  left: number;
  top: number;
  arrowX: number;
  placement: "above" | "below";
}

type TooltipStyle = CSSProperties & {
  "--unavailable-reason-arrow-x": string;
};

export default function UnavailableReason({
  reason,
  children,
  className,
}: Props) {
  const wrapperRef = useRef<HTMLDivElement>(null);
  const tooltipRef = useRef<HTMLDivElement>(null);
  const [open, setOpen] = useState(false);
  const [position, setPosition] = useState<TooltipPosition | null>(null);

  /**
   * The tooltip lives in a body portal because the settings panel scrolls.
   * Compute its coordinates in viewport space so it cannot be clipped by the
   * panel or hidden behind its neighbours.
   */
  const updateTooltipPosition = useEffectEvent(() => {
    const wrapper = wrapperRef.current;
    const tooltip = tooltipRef.current;

    if (!wrapper || !tooltip) {
      return;
    }

    const wrapperRect = wrapper.getBoundingClientRect();
    const tooltipRect = tooltip.getBoundingClientRect();
    const tooltipGap = 8;
    const viewportPadding = 8;
    const titleBarClearance = 52;

    const roomAbove = wrapperRect.top - titleBarClearance;
    const roomBelow = window.innerHeight - wrapperRect.bottom - viewportPadding;
    const placement =
      roomAbove >= tooltipRect.height + tooltipGap || roomAbove >= roomBelow
        ? "above"
        : "below";

    const idealLeft =
      wrapperRect.left + wrapperRect.width / 2 - tooltipRect.width / 2;
    const maxLeft = Math.max(
      viewportPadding,
      window.innerWidth - tooltipRect.width - viewportPadding,
    );
    const left = Math.min(Math.max(idealLeft, viewportPadding), maxLeft);
    const maxTop = Math.max(
      titleBarClearance,
      window.innerHeight - tooltipRect.height - viewportPadding,
    );
    const top =
      placement === "above"
        ? Math.max(
            titleBarClearance,
            wrapperRect.top - tooltipRect.height - tooltipGap,
          )
        : Math.min(
            Math.max(titleBarClearance, wrapperRect.bottom + tooltipGap),
            maxTop,
          );
    const arrowX = Math.min(
      Math.max(wrapperRect.left + wrapperRect.width / 2 - left, 12),
      Math.max(12, tooltipRect.width - 12),
    );

    setPosition({ left, top, arrowX, placement });
  });

  useLayoutEffect(() => {
    if (!open) {
      return;
    }

    updateTooltipPosition();

    const handleWindowChange = () => {
      updateTooltipPosition();
    };

    window.addEventListener("resize", handleWindowChange);
    window.addEventListener("scroll", handleWindowChange, true);

    return () => {
      window.removeEventListener("resize", handleWindowChange);
      window.removeEventListener("scroll", handleWindowChange, true);
    };
  }, [open]);

  if (!reason) {
    return <>{children}</>;
  }

  return (
    <>
      <div
        ref={wrapperRef}
        className={`unavailable-reason ${className ?? ""}`.trim()}
        onMouseEnter={() => setOpen(true)}
        onMouseLeave={() => setOpen(false)}
        onFocusCapture={() => setOpen(true)}
        onBlurCapture={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget)) {
            setOpen(false);
          }
        }}
      >
        {children}
      </div>
      {open &&
        createPortal(
          <div
            ref={tooltipRef}
            role="tooltip"
            className="unavailable-reason-tooltip"
            data-placement={position?.placement ?? "above"}
            data-ready={position ? "true" : "false"}
            style={
              {
                left: `${position?.left ?? 0}px`,
                top: `${position?.top ?? 0}px`,
                visibility: position ? "visible" : "hidden",
                "--unavailable-reason-arrow-x": `${position?.arrowX ?? 0}px`,
              } as TooltipStyle
            }
          >
            {reason}
          </div>,
          document.body,
        )}
    </>
  );
}
