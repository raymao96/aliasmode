import { expect, test } from "bun:test";
import { readThemeChoice, themeCookie } from "./theme.ts";

test("theme cookie survives loopback port changes and wins over local storage", () => {
  expect(readThemeChoice("other=value; aliasmode.shell.theme=twilight", "nordic")).toBe("twilight");
  expect(readThemeChoice("aliasmode.shell.theme=nordic", "twilight")).toBe("nordic");
  expect(readThemeChoice("other=value; aliasmode.shell.theme=dark", "light")).toBe("twilight");
  expect(readThemeChoice("aliasmode.shell.theme=system", "dark")).toBe("nordic");
  expect(readThemeChoice("aliasmode.shell.theme=light", "dark")).toBe("nordic");
});

test("theme selection falls back safely when the cookie is absent or invalid", () => {
  expect(readThemeChoice("", "dark")).toBe("twilight");
  expect(readThemeChoice("", "nordic")).toBe("nordic");
  expect(readThemeChoice("aliasmode.shell.theme=invalid", "system")).toBe("nordic");
  expect(readThemeChoice("aliasmode.shell.theme=invalid", "invalid")).toBe("twilight");
});

test("theme cookie is host-only, persistent, and valid on the loopback HTTP origin", () => {
  expect(themeCookie("twilight")).toBe(
    "aliasmode.shell.theme=twilight; Path=/; Max-Age=31536000; SameSite=Strict",
  );
  expect(themeCookie("nordic")).toBe(
    "aliasmode.shell.theme=nordic; Path=/; Max-Age=31536000; SameSite=Strict",
  );
  expect(themeCookie("twilight")).not.toContain("Domain=");
  expect(themeCookie("twilight")).not.toContain("Secure");
});
