export const UI_SCALE_KEY = "aliasmode.shell.uiScale";

export const UI_SCALE_OPTIONS = [0.85, 0.9, 1, 1.1, 1.25, 1.4, 1.5] as const;

export type UiScaleChoice = (typeof UI_SCALE_OPTIONS)[number];

export const DEFAULT_UI_SCALE: UiScaleChoice = 1;
export const MIN_UI_SCALE: UiScaleChoice = UI_SCALE_OPTIONS[0];
export const MAX_UI_SCALE: UiScaleChoice = UI_SCALE_OPTIONS[UI_SCALE_OPTIONS.length - 1]!;

export function parseUiScale(raw: string | number | null | undefined): UiScaleChoice | null {
  if (raw == null) return null;
  const trimmed = typeof raw === "number" ? String(raw) : raw.trim();
  if (!trimmed) return null;
  const num = Number(trimmed);
  if (!Number.isFinite(num) || num < 0.5 || num > 2.5) return null;
  let nearest: UiScaleChoice = DEFAULT_UI_SCALE;
  let minDiff = Infinity;
  for (const option of UI_SCALE_OPTIONS) {
    const diff = Math.abs(option - num);
    if (diff < minDiff) {
      minDiff = diff;
      nearest = option;
    }
  }
  return nearest;
}

function readCookieValue(cookieHeader: string, key: string): string | null {
  for (const part of cookieHeader.split(";")) {
    const eq = part.indexOf("=");
    if (eq === -1) continue;
    const name = part.slice(0, eq).trim();
    if (name === key) {
      return part.slice(eq + 1).trim();
    }
  }
  return null;
}

/**
 * Read the persisted UI scale. Same host-bound cookie + localStorage pattern
 * as theme.ts so the desktop shell keeps the setting across ephemeral loopback ports.
 */
export function readUiScaleChoice(cookieHeader: string, stored: string | null): UiScaleChoice {
  return (
    parseUiScale(stored) ??
    parseUiScale(readCookieValue(cookieHeader, UI_SCALE_KEY)) ??
    DEFAULT_UI_SCALE
  );
}

export function uiScaleCookie(choice: UiScaleChoice): string {
  return `${UI_SCALE_KEY}=${choice}; Path=/; Max-Age=31536000; SameSite=Strict`;
}

export function stepUiScale(current: UiScaleChoice, direction: -1 | 1): UiScaleChoice {
  const idx = UI_SCALE_OPTIONS.indexOf(current);
  const baseIdx = idx === -1 ? UI_SCALE_OPTIONS.indexOf(DEFAULT_UI_SCALE) : idx;
  const nextIdx = Math.min(UI_SCALE_OPTIONS.length - 1, Math.max(0, baseIdx + direction));
  return UI_SCALE_OPTIONS[nextIdx]!;
}

export function formatUiScalePercent(scale: UiScaleChoice): string {
  return `${Math.round(scale * 100)}%`;
}
