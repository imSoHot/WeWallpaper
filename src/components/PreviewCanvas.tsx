import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { SyntheticEvent } from "react";

import { MAX_LOGO_WIDTH, MIN_LOGO_WIDTH, SAFE_AREA_INSET, clamp } from "../constants";
import type { LogoConfig, WallpaperItem } from "../types";

type Interaction = "idle" | "drag" | "resize";

interface PreviewCanvasProps {
  item: WallpaperItem | null;
  logo: LogoConfig;
  logoDataUrl: string | null;
  disabled?: boolean;
  onLogoChange: (patch: Partial<LogoConfig>) => void;
}

export default function PreviewCanvas({
  item,
  logo,
  logoDataUrl,
  disabled = false,
  onLogoChange,
}: PreviewCanvasProps) {
  const hostRef = useRef<HTMLDivElement>(null);
  const boxRef = useRef<HTMLDivElement>(null);
  const [natural, setNatural] = useState({ width: 16, height: 9 });
  const [box, setBox] = useState({ width: 0, height: 0 });
  const [interaction, setInteraction] = useState<Interaction>("idle");

  useLayoutEffect(() => {
    const host = hostRef.current;
    if (!host) return undefined;
    const measure = () => {
      const rect = host.getBoundingClientRect();
      if (rect.width <= 0 || rect.height <= 0) return;
      const scale = Math.min(rect.width / natural.width, rect.height / natural.height);
      setBox({
        width: Math.round(natural.width * scale),
        height: Math.round(natural.height * scale),
      });
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(host);
    return () => observer.disconnect();
  }, [natural]);

  const editable = Boolean(item && logo.enabled && logoDataUrl) && !disabled;

  useEffect(() => {
    if (interaction === "idle") return undefined;
    const handleMove = (event: PointerEvent) => {
      const rect = boxRef.current?.getBoundingClientRect();
      if (!rect || rect.width <= 0 || rect.height <= 0) return;
      if (interaction === "drag") {
        onLogoChange({
          x_ratio: clamp((event.clientX - rect.left) / rect.width, 0, 1),
          y_ratio: clamp((event.clientY - rect.top) / rect.height, 0, 1),
        });
        return;
      }
      const centerX = rect.left + logo.x_ratio * rect.width;
      const halfWidth = Math.abs(event.clientX - centerX);
      onLogoChange({
        width_ratio: clamp((halfWidth * 2) / rect.width, MIN_LOGO_WIDTH, MAX_LOGO_WIDTH),
      });
    };
    const handleUp = () => setInteraction("idle");
    window.addEventListener("pointermove", handleMove);
    window.addEventListener("pointerup", handleUp);
    window.addEventListener("pointercancel", handleUp);
    return () => {
      window.removeEventListener("pointermove", handleMove);
      window.removeEventListener("pointerup", handleUp);
      window.removeEventListener("pointercancel", handleUp);
    };
  }, [interaction, logo.x_ratio, onLogoChange]);

  const handleImageLoad = (event: SyntheticEvent<HTMLImageElement>) => {
    const image = event.currentTarget;
    setNatural({
      width: image.naturalWidth || 16,
      height: image.naturalHeight || 9,
    });
  };

  return (
    <div ref={hostRef} className="relative flex h-full min-h-0 w-full items-center justify-center">
      {item ? (
        <div
          ref={boxRef}
          className="relative overflow-hidden rounded-lg bg-neutral-800 shadow-lg shadow-black/40"
          style={{ width: box.width, height: box.height }}
        >
          <img
            src={item.url}
            alt={item.title || item.date}
            className="h-full w-full select-none object-cover"
            draggable={false}
            onLoad={handleImageLoad}
          />

          <div
            className="pointer-events-none absolute rounded-sm border border-dashed border-white/25"
            style={{
              inset: `${SAFE_AREA_INSET * 100}%`,
              boxShadow: "0 0 0 9999px rgba(0, 0, 0, 0.32)",
            }}
          />

          {interaction !== "idle" ? (
            <>
              <div className="pointer-events-none absolute inset-y-0 left-1/2 w-px bg-white/50" />
              <div className="pointer-events-none absolute inset-x-0 top-1/2 h-px bg-white/50" />
            </>
          ) : null}

          {editable ? (
            <div
              className={`absolute -translate-x-1/2 -translate-y-1/2 ${
                interaction === "drag" ? "cursor-grabbing" : "cursor-grab"
              }`}
              style={{
                left: `${logo.x_ratio * 100}%`,
                top: `${logo.y_ratio * 100}%`,
                width: `${logo.width_ratio * 100}%`,
              }}
              onPointerDown={(event) => {
                event.preventDefault();
                setInteraction("drag");
              }}
              onDoubleClick={() => onLogoChange({ x_ratio: 0.5, y_ratio: 0.86 })}
              onWheel={(event) =>
                onLogoChange({
                  width_ratio: clamp(
                    logo.width_ratio - event.deltaY * 0.0004,
                    MIN_LOGO_WIDTH,
                    MAX_LOGO_WIDTH,
                  ),
                })
              }
            >
              <img
                src={logoDataUrl ?? undefined}
                alt="LOGO"
                className="pointer-events-none w-full select-none drop-shadow"
                draggable={false}
              />
              <span
                className="absolute -bottom-1.5 -right-1.5 h-3 w-3 cursor-nwse-resize rounded-sm border border-white bg-sky-500"
                onPointerDown={(event) => {
                  event.stopPropagation();
                  setInteraction("resize");
                }}
              />
            </div>
          ) : null}

          <div className="pointer-events-none absolute left-3 top-3 rounded bg-black/55 px-2 py-1 text-[11px] text-neutral-100">
            {box.width > 0 ? `${natural.width} × ${natural.height}` : "加载中"}
          </div>
        </div>
      ) : (
        <div className="flex h-full w-full items-center justify-center rounded-lg border border-dashed border-neutral-800 text-[13px] text-neutral-600">
          暂无可预览的壁纸
        </div>
      )}
    </div>
  );
}
