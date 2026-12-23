import { DEFAULT_THEME_ID, THEMES, THEME_GROUPS, colorWithAlpha, getTheme, type ThemeGroup } from "$lib/theme/themes";

const STORAGE_KEY = "vaultix.ui.theme.v1";

export const themeState = $state({
  selectedId: DEFAULT_THEME_ID,
  initialized: false
});
export type ThemeStudioFilter = "Все темы" | "Избранные" | ThemeGroup;

const THEME_STUDIO_STORAGE_KEY = "vaultix.ui.theme-studio.v1";

export const themeStudioState = $state<{
  activeGroup: ThemeStudioFilter;
  favoriteIds: string[];
  initialized: boolean;
}>({
  activeGroup: "Все темы",
  favoriteIds: [],
  initialized: false
});

function persistThemeStudioPreferences(): void {
  if (typeof window === "undefined") return;

  try {
    window.localStorage.setItem(THEME_STUDIO_STORAGE_KEY, JSON.stringify({
      activeGroup: themeStudioState.activeGroup,
      favoriteIds: themeStudioState.favoriteIds
    }));
  } catch {
    // Недоступность localStorage не мешает пользоваться темами в текущем окне.
  }
}

export function initializeThemeStudioPreferences(): void {
  if (themeStudioState.initialized || typeof window === "undefined") return;

  try {
    const raw = window.localStorage.getItem(THEME_STUDIO_STORAGE_KEY);
    if (raw) {
      const parsed: unknown = JSON.parse(raw);
      if (parsed && typeof parsed === "object") {
        const preferences = parsed as { activeGroup?: unknown; favoriteIds?: unknown };
        const savedGroup = preferences.activeGroup;
        if (
          typeof savedGroup === "string" &&
          (savedGroup === "Избранные" || (THEME_GROUPS as readonly string[]).includes(savedGroup))
        ) {
          themeStudioState.activeGroup = savedGroup as ThemeStudioFilter;
        }

        if (Array.isArray(preferences.favoriteIds)) {
          themeStudioState.favoriteIds = Array.from(new Set(
            preferences.favoriteIds.filter((id: unknown): id is string =>
              typeof id === "string" && THEMES.some((theme) => theme.id === id)
            )
          ));
        }
      }
    }
  } catch {
    // Повреждённые пользовательские настройки заменяются безопасными значениями по умолчанию.
    themeStudioState.activeGroup = "Все темы";
    themeStudioState.favoriteIds = [];
  }

  themeStudioState.initialized = true;
}

export function setThemeStudioGroup(group: ThemeStudioFilter): void {
  themeStudioState.activeGroup = group;
  persistThemeStudioPreferences();
}

export function toggleFavoriteTheme(themeId: string): void {
  if (!THEMES.some((theme) => theme.id === themeId)) return;

  themeStudioState.favoriteIds = themeStudioState.favoriteIds.includes(themeId)
    ? themeStudioState.favoriteIds.filter((id) => id !== themeId)
    : [...themeStudioState.favoriteIds, themeId];

  persistThemeStudioPreferences();
}

export function isFavoriteTheme(themeId: string): boolean {
  return themeStudioState.favoriteIds.includes(themeId);
}

export function applyTheme(themeId: string): void {
  const theme = getTheme(themeId);
  themeState.selectedId = theme.id;

  if (typeof document === "undefined") return;

  const root = document.documentElement;
  root.dataset.theme = theme.id;
  root.dataset.themeMode = theme.mode;

  const variables: Record<string, string> = {
    "--vx-bg": theme.background,
    "--vx-sidebar": theme.sidebar,
    "--vx-topbar": colorWithAlpha(theme.sidebar, theme.mode === "light" ? 0.92 : 0.88),
    "--vx-surface": theme.surface,
    "--vx-surface-hover": colorWithAlpha(theme.accent, theme.mode === "light" ? 0.08 : 0.12),
    "--vx-surface-raised": theme.raised,
    "--vx-input-bg": theme.mode === "light" ? colorWithAlpha(theme.background, 0.72) : colorWithAlpha("#000000", 0.2),
    "--vx-border": theme.mode === "light" ? "rgba(25, 39, 58, .12)" : "rgba(255, 255, 255, .09)",
    "--vx-border-strong": theme.mode === "light" ? "rgba(25, 39, 58, .2)" : "rgba(255, 255, 255, .16)",
    "--vx-accent": theme.accent,
    "--vx-accent-hover": theme.accentHover,
    "--vx-accent-soft": colorWithAlpha(theme.accent, 0.16),
    "--vx-accent-gradient": theme.gradient
      ? `linear-gradient(135deg, ${theme.accent}, ${theme.accentHover})`
      : `linear-gradient(135deg, ${theme.accent}, ${theme.accentHover})`,
    "--vx-text": theme.text,
    "--vx-text-secondary": theme.secondary,
    "--vx-text-muted": theme.muted,
    "--vx-success": theme.mode === "light" ? "#23845b" : "#4ed5a1",
    "--vx-warning": theme.mode === "light" ? "#a76513" : "#f0bd70",
    "--vx-danger": theme.mode === "light" ? "#bd344b" : "#ff7589",
    "--vx-app-background": theme.gradient ?? theme.background,
    "--vx-glass-blur": theme.effect === "glass" ? "22px" : "0px",
    "--vx-glass-opacity": theme.effect === "glass" ? "78%" : "100%",
    "--vx-glow": theme.effect === "neon"
      ? `0 0 24px ${colorWithAlpha(theme.accent, 0.2)}`
      : theme.effect === "psychedelic"
        ? `0 0 30px ${colorWithAlpha(theme.accent, 0.14)}`
        : "0 0 0 transparent"
  };

  for (const [name, value] of Object.entries(variables)) {
    root.style.setProperty(name, value);
  }

  root.style.colorScheme = theme.mode;
  document.querySelector('meta[name="theme-color"]')?.setAttribute("content", theme.background);
}

export function setTheme(themeId: string): void {
  const theme = getTheme(themeId);
  applyTheme(theme.id);

  if (typeof window !== "undefined") {
    try {
      window.localStorage.setItem(STORAGE_KEY, theme.id);
    } catch {
      // Недоступность localStorage не должна мешать переключению темы в текущем окне.
    }
  }
}

export function initializeTheme(): void {
  if (themeState.initialized || typeof window === "undefined") return;

  let storedTheme = DEFAULT_THEME_ID;
  try {
    storedTheme = window.localStorage.getItem(STORAGE_KEY) ?? DEFAULT_THEME_ID;
  } catch {
    // Используем стандартную тему, если хранилище настроек недоступно.
  }

  initializeThemeStudioPreferences();
  applyTheme(storedTheme);
  themeState.initialized = true;
}

export function resetTheme(): void {
  setTheme(DEFAULT_THEME_ID);
}

// Возвращаем тему по текущему состоянию вместо экспорта module-level $derived.
export function getActiveTheme() {
  return getTheme(themeState.selectedId);
}
