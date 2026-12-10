import type { LogoConfig } from "./types";

export const OLDEST_DATE = "2023-02-01";
export const SAFE_AREA_INSET = 0.06;
export const MIN_LOGO_WIDTH = 0.05;
export const MAX_LOGO_WIDTH = 0.8;

export const DEFAULT_LOGO: LogoConfig = {
  enabled: true,
  logo_path: null,
  x_ratio: 0.5,
  y_ratio: 0.86,
  width_ratio: 0.3,
};

export function todayString(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

export function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}
