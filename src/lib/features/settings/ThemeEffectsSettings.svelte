<script lang="ts">
  import {
    setThemeEffectIntensity,
    setThemeEffectPreset,
    setThemeEffectsEnabled,
    themeEffectsState,
    type ThemeEffectIntensity,
    type ThemeEffectPreset
  } from "$lib/stores/theme.svelte";

  function handlePresetChange(event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value as ThemeEffectPreset;
    setThemeEffectPreset(value);
  }

  function handleIntensityChange(event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value as ThemeEffectIntensity;
    setThemeEffectIntensity(value);
  }
</script>

<section class="theme-effects-settings" aria-labelledby="theme-effects-title">
  <div class="effects-heading">
    <div>
      <span class="effects-eyebrow">AMBIENT / 02</span>
      <h2 id="theme-effects-title">Атмосферные эффекты</h2>
      <p>Фоновые анимации можно менять независимо от цветовой темы. Настройки сохраняются локально.</p>
    </div>
    <label class="effects-toggle">
      <input
        type="checkbox"
        checked={themeEffectsState.enabled}
        onchange={(event) => setThemeEffectsEnabled((event.currentTarget as HTMLInputElement).checked)}
      />
      <span>Включить эффекты</span>
    </label>
  </div>

  <div class="effects-controls">
    <label class="effect-control">
      <span>Стиль эффекта</span>
      <select value={themeEffectsState.preset} onchange={handlePresetChange} disabled={!themeEffectsState.enabled}>
        <option value="auto">Автоматически по теме</option>
        <option value="none">Без эффекта</option>
        <option value="snow">Снег</option>
        <option value="sun-dust">Солнечная пыль</option>
        <option value="petals">Лепестки</option>
        <option value="leaves">Осенние листья</option>
        <option value="embers">Тлеющие искры</option>
        <option value="sparkles">Праздничное сияние</option>
        <option value="aurora">Северное сияние</option>
        <option value="orbs">Плавающие частицы</option>
        <option value="bubbles">Мыльные пузыри</option>
        <option value="neon">Неоновое сияние</option>
        <option value="matrix">Цифровой дождь</option>
        <option value="fireflies">Светлячки</option>
        <option value="pixel-dust">Пиксельная пыль</option>
      </select>
    </label>

    <label class="effect-control">
      <span>Интенсивность</span>
      <select value={themeEffectsState.intensity} onchange={handleIntensityChange} disabled={!themeEffectsState.enabled || themeEffectsState.preset === "none"}>
        <option value="low">Низкая</option>
        <option value="balanced">Средняя</option>
        <option value="high">Высокая</option>
      </select>
    </label>
  </div>
</section>

<style>
  .theme-effects-settings {
    display:flex;
    flex-direction:column;
    gap:16px;
    margin:16px 0;
    padding:18px 20px;
    color:var(--vx-text);
    background:var(--vx-surface);
    border:1px solid var(--vx-border);
    border-radius:var(--vx-radius-lg, 14px);
    box-shadow:var(--vx-shadow);
  }
  .effects-heading { display:flex; align-items:flex-start; justify-content:space-between; gap:18px; }
  .effects-eyebrow { color:var(--vx-accent); font-size:8px; font-weight:750; letter-spacing:1.2px; }
  .effects-heading h2 { margin:5px 0; color:var(--vx-text); font-size:14px; }
  .effects-heading p { max-width:620px; margin:0; color:var(--vx-text-muted); font-size:10px; line-height:1.6; }
  .effects-toggle { display:inline-flex; flex:0 0 auto; align-items:center; gap:8px; padding:8px 11px; border:1px solid var(--vx-border); border-radius:9px; color:var(--vx-text-secondary); background:var(--vx-surface-raised); font-size:10px; cursor:pointer; }
  .effects-toggle input { accent-color:var(--vx-accent); }
  .effects-controls { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:12px; }
  .effect-control { display:flex; flex-direction:column; gap:6px; min-width:0; color:var(--vx-text-secondary); font-size:10px; }
  .effect-control select { width:100%; min-height:36px; padding:0 10px; color:var(--vx-text); background:var(--vx-input-bg); border:1px solid var(--vx-border-strong); border-radius:8px; font:inherit; }
  .effect-control select:disabled { opacity:.5; cursor:not-allowed; }
  @media(max-width:640px) {
    .effects-heading { flex-direction:column; }
    .effects-controls { grid-template-columns:1fr; }
  }
  @media(prefers-reduced-motion:reduce) {
    .theme-effects-settings { animation:none; }
  }
</style>
