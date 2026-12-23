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

export type ThemeEffectPreset =
  | "auto" | "none" | "snow" | "sun-dust" | "petals" | "leaves"
  | "embers" | "sparkles" | "aurora" | "orbs" | "bubbles" | "neon"
  | "matrix" | "fireflies" | "pixel-dust" | "waves" | "heat-haze"
  | "fog" | "sun-rays" | "stars" | "galaxy" | "rain" | "glitch"
  | "palms" | "butterflies" | "ice-crystals" | "lava" | "grid"
  | "scanlines" | "runes" | "clouds" | "caustics" | "gradient"
  | "grain" | "kaleidoscope";
export type ThemeEffectIntensity = "low" | "balanced" | "high";
export type ActiveThemeEffect = Exclude<ThemeEffectPreset, "auto">;

const THEME_EFFECTS_STORAGE_KEY = "vaultix.ui.effects.v1";
const THEME_EFFECT_PRESETS: readonly ThemeEffectPreset[] = [
  "auto", "none", "snow", "sun-dust", "petals", "leaves", "embers",
  "sparkles", "aurora", "orbs", "bubbles", "neon", "matrix", "fireflies",
  "pixel-dust", "waves", "heat-haze", "fog", "sun-rays", "stars", "galaxy",
  "rain", "glitch", "palms", "butterflies", "ice-crystals", "lava", "grid",
  "scanlines", "runes", "clouds", "caustics", "gradient", "grain", "kaleidoscope"
];

export const themeEffectsState = $state<{
  enabled: boolean;
  texturesEnabled: boolean;
  interactiveEnabled: boolean;
  preset: ThemeEffectPreset;
  intensity: ThemeEffectIntensity;
  initialized: boolean;
}>({
  enabled: true,
  texturesEnabled: true,
  interactiveEnabled: false,
  preset: "auto",
  intensity: "low",
  initialized: false
});

function persistThemeEffectsPreferences(): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.setItem(THEME_EFFECTS_STORAGE_KEY, JSON.stringify({
      enabled: themeEffectsState.enabled,
      texturesEnabled: themeEffectsState.texturesEnabled,
      interactiveEnabled: themeEffectsState.interactiveEnabled,
      preset: themeEffectsState.preset,
      intensity: themeEffectsState.intensity
    }));
  } catch {
    // Недоступность localStorage не должна отключать тему или настройки Vault.
  }
}

/** Загружаем параметры эффектов отдельно от темы и читаем старый формат настроек. */
export function initializeThemeEffectsPreferences(): void {
  if (themeEffectsState.initialized || typeof window === "undefined") return;
  try {
    const raw = window.localStorage.getItem(THEME_EFFECTS_STORAGE_KEY);
    if (raw) {
      const parsed: unknown = JSON.parse(raw);
      if (parsed && typeof parsed === "object") {
        const preferences = parsed as {
          enabled?: unknown;
          texturesEnabled?: unknown;
          interactiveEnabled?: unknown;
          preset?: unknown;
          intensity?: unknown;
        };
        if (typeof preferences.enabled === "boolean") themeEffectsState.enabled = preferences.enabled;
        if (typeof preferences.texturesEnabled === "boolean") themeEffectsState.texturesEnabled = preferences.texturesEnabled;
        if (typeof preferences.interactiveEnabled === "boolean") themeEffectsState.interactiveEnabled = preferences.interactiveEnabled;
        if (typeof preferences.preset === "string" && THEME_EFFECT_PRESETS.includes(preferences.preset as ThemeEffectPreset)) {
          themeEffectsState.preset = preferences.preset as ThemeEffectPreset;
        }
        if (preferences.intensity === "low" || preferences.intensity === "balanced" || preferences.intensity === "high") {
          themeEffectsState.intensity = preferences.intensity;
        }
      }
    }
  } catch {
    themeEffectsState.enabled = true;
    themeEffectsState.texturesEnabled = true;
    themeEffectsState.interactiveEnabled = false;
    themeEffectsState.preset = "auto";
    themeEffectsState.intensity = "low";
  }
  themeEffectsState.initialized = true;
}

export function setThemeEffectsEnabled(enabled: boolean): void {
  themeEffectsState.enabled = enabled;
  persistThemeEffectsPreferences();
}
export function setThemeTexturesEnabled(enabled: boolean): void {
  themeEffectsState.texturesEnabled = enabled;
  persistThemeEffectsPreferences();
}
export function setThemeInteractiveEffectsEnabled(enabled: boolean): void {
  themeEffectsState.interactiveEnabled = enabled;
  persistThemeEffectsPreferences();
}
export function setThemeEffectPreset(preset: ThemeEffectPreset): void {
  if (!THEME_EFFECT_PRESETS.includes(preset)) return;
  themeEffectsState.preset = preset;
  persistThemeEffectsPreferences();
}
export function setThemeEffectIntensity(intensity: ThemeEffectIntensity): void {
  if (intensity !== "low" && intensity !== "balanced" && intensity !== "high") return;
  themeEffectsState.intensity = intensity;
  persistThemeEffectsPreferences();
}

// Автоматический профиль каждой темы. none оставляет только палитру и текстуру.
const THEME_EFFECT_BY_THEME: Record<string, ActiveThemeEffect> = {
  "white": "none",
  "black": "orbs",
  "gray": "none",
  "dark-gray": "grain",
  "max-black": "neon",
  "green": "leaves",
  "red": "heat-haze",
  "orange": "sun-rays",
  "purple": "stars",
  "pink": "bubbles",
  "blue-purple-gradient": "gradient",
  "sunset-gradient": "sun-rays",
  "ocean-gradient": "waves",
  "fire-gradient": "embers",
  "aurora-gradient": "aurora",
  "gta6": "palms",
  "neon": "grid",
  "neon-light": "neon",
  "morph": "orbs",
  "glass": "aurora",
  "glass-panel": "bubbles",
  "glass-morphism": "aurora",
  "psychedelic": "kaleidoscope",
  "summer": "sun-rays",
  "winter": "snow",
  "halloween": "fog",
  "christmas": "sparkles",
  "spring": "butterflies",
  "autumn": "leaves",
  "minecraft": "pixel-dust",
  "terraria": "waves",
  "cyberpunk-2077": "rain",
  "retro-gaming": "scanlines",
  "fantasy-rpg": "runes",
  "sci-fi-future": "grid",
  "matrix": "matrix",
  "vaporwave": "grid",
  "minimalist": "none",
  "high-contrast": "none",
  "pastel-dreams": "clouds",
  "industrial": "grain",
  "nature": "leaves",
  "nord": "snow",
  "dracula": "embers",
  "solarized": "sun-dust",
  "space": "stars",
  "underwater": "caustics",
  "desert": "heat-haze",
  "arctic": "ice-crystals",
  "volcanic": "lava",
  "galaxy": "galaxy"
};

export function getActiveThemeEffect(): ActiveThemeEffect {
  if (themeEffectsState.preset !== "auto") return themeEffectsState.preset;
  return THEME_EFFECT_BY_THEME[themeState.selectedId] ?? "orbs";
}

let themeTransitionTimer: number | undefined;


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
  const reduceMotion = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;
  if (themeState.initialized && !reduceMotion) {
    root.classList.add("theme-transitioning");
    if (themeTransitionTimer !== undefined) window.clearTimeout(themeTransitionTimer);
    themeTransitionTimer = window.setTimeout(() => {
      root.classList.remove("theme-transitioning");
      themeTransitionTimer = undefined;
    }, 620);
  }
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
  initializeThemeEffectsPreferences();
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
