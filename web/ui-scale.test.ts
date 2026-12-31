import { describe, expect, test } from "bun:test";
import {
  DEFAULT_UI_SCALE,
  MAX_UI_SCALE,
  MIN_UI_SCALE,
  UI_SCALE_KEY,
  UI_SCALE_OPTIONS,
  formatUiScalePercent,
  parseUiScale,
  readUiScaleChoice,
  stepUiScale,
  uiScaleCookie,
} from "./ui-scale.ts";

describe("ui-scale", () => {
  test("parses valid scale strings and numbers and snaps to nearest preset", () => {
    expect(parseUiScale("1")).toBe(1);
    expect(parseUiScale("1.25")).toBe(1.25);
    expect(parseUiScale("0.85")).toBe(0.85);
    expect(parseUiScale(1.5)).toBe(1.5);
    expect(parseUiScale("1.12")).toBe(1.1);
    expect(parseUiScale(" 1.4 ")).toBe(1.4);
  });

  test("rejects invalid or out-of-range values", () => {
    expect(parseUiScale(null)).toBeNull();
    expect(parseUiScale(undefined)).toBeNull();
    expect(parseUiScale("")).toBeNull();
    expect(parseUiScale("abc")).toBeNull();
    expect(parseUiScale("0")).toBeNull();
    expect(parseUiScale("125")).toBeNull();
    expect(parseUiScale("NaN")).toBeNull();
  });

  test("reads persisted scale from localStorage first, then cookie, then default", () => {
    expect(readUiScaleChoice("", null)).toBe(DEFAULT_UI_SCALE);
    expect(readUiScaleChoice(`${UI_SCALE_KEY}=1.25`, null)).toBe(1.25);
    expect(readUiScaleChoice(`other=1; ${UI_SCALE_KEY}=1.4; foo=bar`, null)).toBe(1.4);
    expect(readUiScaleChoice(`${UI_SCALE_KEY}=1.25`, "1.1")).toBe(1.1);
    expect(readUiScaleChoice(`${UI_SCALE_KEY}=1.25`, "invalid")).toBe(1.25);
    expect(readUiScaleChoice(`${UI_SCALE_KEY}=invalid`, null)).toBe(DEFAULT_UI_SCALE);
  });

  test("formats host-bound cookie with one-year persistence", () => {
    expect(uiScaleCookie(1.25)).toBe(
      `${UI_SCALE_KEY}=1.25; Path=/; Max-Age=31536000; SameSite=Strict`,
    );
  });

  test("steps up and down through presets and clamps at bounds", () => {
    expect(stepUiScale(1, 1)).toBe(1.1);
    expect(stepUiScale(1.1, 1)).toBe(1.25);
    expect(stepUiScale(MAX_UI_SCALE, 1)).toBe(MAX_UI_SCALE);
    expect(stepUiScale(1, -1)).toBe(0.9);
    expect(stepUiScale(MIN_UI_SCALE, -1)).toBe(MIN_UI_SCALE);
    expect(UI_SCALE_OPTIONS.length).toBeGreaterThanOrEqual(5);
  });

  test("formats percentage labels cleanly", () => {
    expect(formatUiScalePercent(0.85)).toBe("85%");
    expect(formatUiScalePercent(1)).toBe("100%");
    expect(formatUiScalePercent(1.25)).toBe("125%");
    expect(formatUiScalePercent(1.5)).toBe("150%");
  });
});
