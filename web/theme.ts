export const THEME_KEY = "aliasmode.shell.theme";

export type ThemeChoice = "twilight" | "nordic";

function normalizeTheme(value: string | null | undefined): ThemeChoice | null {
  if (value === "twilight" || value === "dark") return "twilight";
  if (value === "nordic" || value === "light" || value === "system") return "nordic";
  return null;
}

export function readThemeChoice(cookieHeader: string, stored: string | null): ThemeChoice {
  const prefix = `${THEME_KEY}=`;
  for (const part of cookieHeader.split(";")) {
    const cookie = part.trim();
    if (!cookie.startsWith(prefix)) continue;
    const value = normalizeTheme(cookie.slice(prefix.length));
    if (value) return value;
  }
  return normalizeTheme(stored) ?? "twilight";
}

export function themeCookie(choice: ThemeChoice): string {
  return `${THEME_KEY}=${choice}; Path=/; Max-Age=31536000; SameSite=Strict`;
}
