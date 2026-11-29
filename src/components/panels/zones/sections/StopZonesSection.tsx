import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { Settings, StopZone } from "../../../../store";
import { createStopZoneId } from "../../../../settingsSchema";
import { logDiagnostic } from "../../../../diagnostics";
import {
  LINUX_ALPHA_STOP_ZONE_DRAW_DISABLED,
  LINUX_ALPHA_UNAVAILABLE_TEXT,
} from "../../../../linuxAlpha";
import LinuxAlphaUnavailable from "../../../LinuxAlphaUnavailable";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  NumInput,
  AdvDropdown,
  CardDivider,
  Disableable,
  ToggleBtn,
} from "../../advanced/sections/shared";
import {
  STOP_ZONE_COORD_MAX,
  STOP_ZONE_COORD_MIN,
  linePreviewPoints,
  lineToZone,
  zoneToLine,
} from "./stopZoneLine";

interface Props {
  settings: Settings;
  update: (patch: Partial<Settings>) => void;
  showInfo: boolean;
}

interface StopZonePickedPayload {
  x: number;
  y: number;
  width: number;
  height: number;
}

const ACTION_OPTIONS = [
  { value: "stop", label: "Stop" },
  { value: "pause", label: "Pause" },
  { value: "start", label: "Start" },
] as const;

export default function StopZonesSection({ settings, update }: Props) {
  const [drawingIndex, setDrawingIndex] = useState<number | null>(null);
  const [showDocs, setShowDocs] = useState(false);
  const [showBottomFade, setShowBottomFade] = useState(false);
  const updateRef = useRef(update);
  const zonesRef = useRef<StopZone[]>(settings.stopZones ?? []);
  const pendingIndexRef = useRef<number | null>(null);
  const listViewportRef = useRef<HTMLDivElement | null>(null);

  const zones = useMemo(() => settings.stopZones ?? [], [settings.stopZones]);

  useEffect(() => {
    updateRef.current = update;
  }, [update]);

  useEffect(() => {
    zonesRef.current = zones;
  }, [zones]);

  useEffect(() => {
    let disposed = false;
    let unlistenPicked: (() => void) | null = null;
    let unlistenEnded: (() => void) | null = null;

    void listen<StopZonePickedPayload>("custom-stop-zone-picked", (event) => {
      const idx = pendingIndexRef.current;
      if (idx === null) return;
      const current = [...(zonesRef.current ?? [])];
      if (idx < 0 || idx >= current.length) return;
      current[idx] = {
        ...current[idx],
        x: event.payload.x,
        y: event.payload.y,
        width: Math.max(1, event.payload.width),
        height: Math.max(1, event.payload.height),
      };
      updateRef.current({ stopZones: current });
      pendingIndexRef.current = null;
      setDrawingIndex(null);
    }).then((cleanup) => {
      if (disposed) {
        cleanup();
      } else {
        unlistenPicked = cleanup;
      }
    });

    void listen("custom-stop-zone-pick-ended", () => {
      pendingIndexRef.current = null;
      setDrawingIndex(null);
    }).then((cleanup) => {
      if (disposed) {
        cleanup();
      } else {
        unlistenEnded = cleanup;
      }
    });

    return () => {
      disposed = true;
      unlistenPicked?.();
      unlistenEnded?.();
      void invoke("cancel_custom_stop_zone_pick");
    };
  }, []);

  const startDraw = useCallback(async (index: number) => {
    if (LINUX_ALPHA_STOP_ZONE_DRAW_DISABLED) return;
    pendingIndexRef.current = index;
    setDrawingIndex(index);
    try {
      await invoke("start_custom_stop_zone_pick");
    } catch (err) {
      pendingIndexRef.current = null;
      setDrawingIndex(null);
      logDiagnostic("StopZonesSection.startDraw", {
        error: String(err),
      });
    }
  }, []);

  const cancelDraw = useCallback(async () => {
    if (LINUX_ALPHA_STOP_ZONE_DRAW_DISABLED) return;
    pendingIndexRef.current = null;
    setDrawingIndex(null);
    try {
      await invoke("cancel_custom_stop_zone_pick");
    } catch (err) {
      logDiagnostic("StopZonesSection.cancelDraw", {
        error: String(err),
      });
    }
  }, []);

  const updateBottomFade = useCallback(() => {
    const viewport = listViewportRef.current;
    if (!viewport) {
      setShowBottomFade(false);
      return;
    }
    const hasOverflow = viewport.scrollHeight - viewport.clientHeight > 6;
    const hasMoreBelow =
      hasOverflow &&
      viewport.scrollHeight - viewport.scrollTop - viewport.clientHeight > 6;
    setShowBottomFade(hasMoreBelow);
  }, []);

  useEffect(() => {
    const viewport = listViewportRef.current;
    if (!viewport) return;

    const handleScroll = () => {
      updateBottomFade();
    };

    viewport.addEventListener("scroll", handleScroll, { passive: true });
    const resizeObserver = new ResizeObserver(() => {
      updateBottomFade();
    });
    resizeObserver.observe(viewport);

    return () => {
      viewport.removeEventListener("scroll", handleScroll);
      resizeObserver.disconnect();
    };
  }, [updateBottomFade]);

  useEffect(() => {
    const frame = window.requestAnimationFrame(() => {
      updateBottomFade();
    });
    return () => window.cancelAnimationFrame(frame);
  }, [zones, updateBottomFade]);

  useEffect(() => {
    if (drawingIndex === null) return;
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      event.preventDefault();
      event.stopPropagation();
      void cancelDraw();
    };
    window.addEventListener("keydown", handleKeyDown, true);
    return () => window.removeEventListener("keydown", handleKeyDown, true);
  }, [cancelDraw, drawingIndex]);

  const updateZone = (index: number, patch: Partial<StopZone>) => {
    const next = zones.map((z, i) => (i === index ? { ...z, ...patch } : z));
    update({ stopZones: next });
  };

  const updateEndpoint = (
    index: number,
    endpoint: "x1" | "y1" | "x2" | "y2",
    value: number,
  ) => {
    const zone = zones[index];
    if (!zone) return;
    const nextLine = { ...zoneToLine(zone), [endpoint]: value };
    updateZone(index, lineToZone(nextLine));
  };

  const removeZone = (index: number) => {
    const next = zones.filter((_, i) => i !== index);
    update({ stopZones: next });
  };

  const addZone = () => {
    const next = [
      ...zones,
      {
        id: createStopZoneId(),
        x: 0,
        y: 0,
        width: 100,
        height: 100,
        action: "stop" as const,
      },
    ];
    update({ stopZones: next });
  };

  return (
    <div className="adv-sectioncontainer adv-stop-zones-card">
      <div className="adv-card-header">
        <span className="adv-card-title">Custom Stop Zones</span>
        <div className="adv-zone-header-actions">
          <button
            type="button"
            className="adv-zone-docs-btn"
            aria-expanded={showDocs}
            onClick={() => setShowDocs((visible) => !visible)}
          >
            {showDocs ? "Hide Docs" : "Docs"}
          </button>
          <ToggleBtn
            value={settings.stopZonesEnabled}
            onChange={(v) => {
              if (drawingIndex !== null && !v) {
                void cancelDraw();
              }
              update({ stopZonesEnabled: v });
            }}
          />
        </div>
      </div>
      <CardDivider />
      <div className="adv-card-desc">
        Each zone is edited as a line between two endpoints. The running clicker
        still uses the full rectangular area, and the overlay still draws it as
        a rectangle.
      </div>
      {showDocs && (
        <div
          className="adv-stop-zone-docs"
          role="region"
          aria-label="Stop zone documentation"
        >
          <strong>Stop zone editor guide</strong>
          <ul>
            <li>
              <strong>Line view:</strong> X1/Y1 is the first corner and X2/Y2 is
              the opposite corner. Dragging one endpoint past the other swaps
              the corners; the stored rectangle is rebuilt from the two points.
            </li>
            <li>
              <strong>Editor only:</strong> the line is a visual shorthand in
              this panel. Failsafe detection and the on-screen overlay keep
              using the rectangle, so nothing changes while the clicker runs.
            </li>
            <li>
              <strong>Stop:</strong> ends the run as soon as the cursor enters
              the zone.
            </li>
            <li>
              <strong>Pause:</strong> holds clicks while the cursor stays inside
              the zone, then resumes when it leaves.
            </li>
            <li>
              <strong>Start:</strong> begins a run on entry and ends that run
              when the cursor leaves.
            </li>
            <li>
              <strong>On Linux:</strong> set the endpoints with the number
              fields. The Windows mouse-drawing picker is not available in this
              build.
            </li>
          </ul>
        </div>
      )}
      <Disableable enabled={settings.stopZonesEnabled}>
        <div className="adv-stop-zone-body">
          <div className="adv-stop-zone-controls">
            {zones.length > 0 && (
              <div style={{ display: "flex", justifyContent: "center" }}>
                <button
                  type="button"
                  className="adv-secondary-btn"
                  onClick={addZone}
                >
                  Add Zone
                </button>
              </div>
            )}
            <div className="adv-stop-zone-list-shell">
              <div ref={listViewportRef} className="adv-stop-zone-list">
                {zones.length === 0 ? (
                  <div className="adv-zones-empty">
                    <button
                      type="button"
                      className="adv-secondary-btn"
                      style={{
                        fontSize: "1rem",
                        padding: "0.75rem 1.5rem",
                        background: "var(--accent-soft)",
                        borderColor: "var(--accent-ring)",
                        color: "var(--text-primary)",
                      }}
                      onClick={addZone}
                    >
                      Add Zone
                    </button>
                    <div className="adv-zones-empty-icon">
                      <svg
                        xmlns="http://www.w3.org/2000/svg"
                        width="24"
                        height="24"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="2"
                        strokeLinecap="round"
                        strokeLinejoin="round"
                      >
                        <rect
                          x="3"
                          y="3"
                          width="18"
                          height="18"
                          rx="2"
                          strokeDasharray="4 3"
                        />
                        <line x1="3" y1="9" x2="21" y2="9" />
                        <line x1="9" y1="3" x2="9" y2="21" />
                      </svg>
                    </div>
                    <div className="adv-zones-empty-title">No zones yet</div>
                    <div className="adv-zones-empty-hint">
                      Click <strong>Add Zone</strong> above, then set the two
                      line endpoints in the row. Click <strong>Docs</strong> for
                      a short guide.
                    </div>
                  </div>
                ) : (
                  zones.map((zone, index) => {
                    const line = zoneToLine(zone);
                    const preview = linePreviewPoints(zone);
                    return (
                      <div key={zone.id} className="adv-zone-row">
                        <span className="adv-zone-index">{index + 1}</span>
                        <label className="adv-numbox-sm adv-zone-coord">
                          <span className="adv-unit">X1</span>
                          <NumInput
                            hoverWheel={false}
                            value={line.x1}
                            onChange={(v) => updateEndpoint(index, "x1", v)}
                            min={STOP_ZONE_COORD_MIN}
                            max={STOP_ZONE_COORD_MAX}
                          />
                        </label>
                        <label className="adv-numbox-sm adv-zone-coord">
                          <span className="adv-unit">Y1</span>
                          <NumInput
                            hoverWheel={false}
                            value={line.y1}
                            onChange={(v) => updateEndpoint(index, "y1", v)}
                            min={STOP_ZONE_COORD_MIN}
                            max={STOP_ZONE_COORD_MAX}
                          />
                        </label>
                        <label className="adv-numbox-sm adv-zone-coord">
                          <span className="adv-unit">X2</span>
                          <NumInput
                            hoverWheel={false}
                            value={line.x2}
                            onChange={(v) => updateEndpoint(index, "x2", v)}
                            min={STOP_ZONE_COORD_MIN}
                            max={STOP_ZONE_COORD_MAX}
                          />
                        </label>
                        <label className="adv-numbox-sm adv-zone-coord">
                          <span className="adv-unit">Y2</span>
                          <NumInput
                            hoverWheel={false}
                            value={line.y2}
                            onChange={(v) => updateEndpoint(index, "y2", v)}
                            min={STOP_ZONE_COORD_MIN}
                            max={STOP_ZONE_COORD_MAX}
                          />
                        </label>
                        <svg
                          className={`adv-zone-line adv-zone-line--${zone.action}`}
                          viewBox="0 0 44 20"
                          preserveAspectRatio="none"
                          aria-hidden="true"
                        >
                          <line
                            x1={preview.x1}
                            y1={preview.y1}
                            x2={preview.x2}
                            y2={preview.y2}
                          />
                          <circle cx={preview.x1} cy={preview.y1} r="1.6" />
                          <circle cx={preview.x2} cy={preview.y2} r="1.6" />
                        </svg>
                        <AdvDropdown
                          hoverWheel={false}
                          value={zone.action}
                          options={ACTION_OPTIONS}
                          onChange={(v) =>
                            updateZone(index, {
                              action: v as "stop" | "pause" | "start",
                            })
                          }
                        />
                        {LINUX_ALPHA_STOP_ZONE_DRAW_DISABLED ? (
                          <LinuxAlphaUnavailable
                            reason={LINUX_ALPHA_UNAVAILABLE_TEXT.stopZoneDraw}
                            className="linux-alpha-unavailable--inline"
                            label="Alpha"
                          >
                            <button
                              type="button"
                              className="adv-zone-draw-btn"
                              disabled
                              onClick={() => undefined}
                            >
                              Edit
                            </button>
                          </LinuxAlphaUnavailable>
                        ) : (
                          <button
                            type="button"
                            className="adv-zone-draw-btn"
                            onClick={() =>
                              void (drawingIndex === index
                                ? cancelDraw()
                                : startDraw(index))
                            }
                          >
                            {drawingIndex === index ? "Cancel" : "Edit"}
                          </button>
                        )}
                        <button
                          type="button"
                          className="adv-click-points-delete"
                          onClick={() => removeZone(index)}
                          aria-label="Delete zone"
                          title="Delete zone"
                        >
                          <svg
                            width="16"
                            height="16"
                            viewBox="0 0 12 12"
                            fill="none"
                            xmlns="http://www.w3.org/2000/svg"
                            aria-hidden="true"
                          >
                            <path
                              d="M2.5 3.5H9.5M4.25 3.5V2.75C4.25 2.34 4.59 2 5 2H7C7.41 2 7.75 2.34 7.75 2.75V3.5M8.75 3.5V9C8.75 9.55 8.3 10 7.75 10H4.25C3.7 10 3.25 9.55 3.25 9V3.5M5 5.25V8.25M7 5.25V8.25"
                              stroke="currentColor"
                              strokeWidth="1.1"
                              strokeLinecap="round"
                              strokeLinejoin="round"
                            />
                          </svg>
                        </button>
                      </div>
                    );
                  })
                )}
              </div>
              {showBottomFade ? (
                <div className="adv-stop-zone-list-fade" />
              ) : null}
            </div>
          </div>
        </div>
      </Disableable>
    </div>
  );
}
