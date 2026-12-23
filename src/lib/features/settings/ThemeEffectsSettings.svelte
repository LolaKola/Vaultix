<script lang="ts">
  import {
    setThemeEffectIntensity,
    setThemeEffectPreset,
    setThemeEffectsEnabled,
    setThemeInteractiveEffectsEnabled,
    setThemeTexturesEnabled,
    themeEffectsState,
    type ThemeEffectIntensity,
    type ThemeEffectPreset
  } from "$lib/stores/theme.svelte";

  function handlePresetChange(event: Event): void {
    setThemeEffectPreset((event.currentTarget as HTMLSelectElement).value as ThemeEffectPreset);
  }
  function handleIntensityChange(event: Event): void {
    setThemeEffectIntensity((event.currentTarget as HTMLSelectElement).value as ThemeEffectIntensity);
  }
</script>

<section class="theme-effects-settings" aria-labelledby="theme-effects-title">
  <div class="effects-heading">
    <div>
      <span class="effects-eyebrow">AMBIENT / 02</span>
      <h2 id="theme-effects-title">Атмосферные эффекты</h2>
      <p>Частицы, текстуры и световые слои. Используй набор выбранной темы или назначь собственный эффект.</p>
    </div>
    <label class="effects-toggle">
      <input type="checkbox" checked={themeEffectsState.enabled} onchange={(event) => setThemeEffectsEnabled((event.currentTarget as HTMLInputElement).checked)}/>
      <span>Анимации</span>
    </label>
  </div>

  <div class="effects-controls">
    <label class="effect-control">
      <span>Анимированный эффект</span>
      <select value={themeEffectsState.preset} onchange={handlePresetChange} disabled={!themeEffectsState.enabled}>
        <optgroup label="Автоматический режим">
          <option value="auto">По выбранной теме</option><option value="none">Без анимации</option>
        </optgroup>
        <optgroup label="Частицы и природа">
          <option value="snow">Снег</option><option value="sun-dust">Солнечная пыль</option><option value="petals">Лепестки</option>
          <option value="butterflies">Бабочки</option><option value="leaves">Осенние листья</option><option value="embers">Искры и угли</option>
          <option value="sparkles">Мерцающие огни</option><option value="stars">Звёзды</option><option value="ice-crystals">Ледяные кристаллы</option>
          <option value="fireflies">Светлячки</option><option value="pixel-dust">Пиксельная пыль</option>
        </optgroup>
        <optgroup label="Атмосфера и движение">
          <option value="aurora">Северное сияние</option><option value="waves">Волны</option><option value="fog">Туман</option>
          <option value="heat-haze">Марево жары</option><option value="sun-rays">Солнечные лучи</option><option value="clouds">Пастельные облака</option>
          <option value="orbs">Плавающие сферы</option><option value="galaxy">Галактическая спираль</option><option value="lava">Потоки лавы</option>
          <option value="caustics">Подводные блики</option>
        </optgroup>
        <optgroup label="Технологии и свет">
          <option value="neon">Неоновое сияние</option><option value="grid">Неоновые сетки</option><option value="matrix">Цифровой дождь Matrix</option>
          <option value="rain">Киберпанк-дождь</option><option value="scanlines">CRT Scanlines</option><option value="glitch">Глитч</option>
          <option value="kaleidoscope">Калейдоскоп</option><option value="palms">Palm silhouettes</option><option value="runes">Магические руны</option>
          <option value="gradient">Движение градиента</option><option value="grain">Киношное зерно</option>
        </optgroup>
      </select>
    </label>
    <label class="effect-control">
      <span>Интенсивность</span>
      <select value={themeEffectsState.intensity} onchange={handleIntensityChange} disabled={!themeEffectsState.enabled || themeEffectsState.preset === "none"}>
        <option value="low">Низкая</option><option value="balanced">Средняя</option><option value="high">Высокая</option>
      </select>
    </label>
  </div>

  <div class="effects-extra-controls">
    <label class="effects-option">
      <input type="checkbox" checked={themeEffectsState.texturesEnabled} onchange={(event) => setThemeTexturesEnabled((event.currentTarget as HTMLInputElement).checked)}/>
      <span><strong>Текстуры и паттерны</strong><small>Шум, сетки, отражения, силуэты и тематические фоновые слои.</small></span>
    </label>
    <label class="effects-option">
      <input type="checkbox" checked={themeEffectsState.interactiveEnabled} onchange={(event) => setThemeInteractiveEffectsEnabled((event.currentTarget as HTMLInputElement).checked)}/>
      <span><strong>Интерактивное освещение</strong><small>Мягкое свечение следует за курсором, при клике появляется ripple-эффект.</small></span>
    </label>
  </div>
</section>

<style>
  .theme-effects-settings { display:flex; flex-direction:column; gap:16px; margin:16px 0; padding:18px 20px; color:var(--vx-text); background:var(--vx-surface); border:1px solid var(--vx-border); border-radius:var(--vx-radius-lg,14px); box-shadow:var(--vx-shadow); }
  .effects-heading { display:flex; align-items:flex-start; justify-content:space-between; gap:18px; }
  .effects-eyebrow { color:var(--vx-accent); font-size:8px; font-weight:750; letter-spacing:1.2px; }
  .effects-heading h2 { margin:5px 0; color:var(--vx-text); font-size:14px; }
  .effects-heading p { max-width:680px; margin:0; color:var(--vx-text-muted); font-size:10px; line-height:1.6; }
  .effects-toggle { display:inline-flex; flex:0 0 auto; align-items:center; gap:8px; padding:8px 11px; border:1px solid var(--vx-border); border-radius:9px; color:var(--vx-text-secondary); background:var(--vx-surface-raised); font-size:10px; cursor:pointer; }
  .effects-toggle input,.effects-option input { accent-color:var(--vx-accent); }
  .effects-controls,.effects-extra-controls { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:12px; }
  .effect-control { display:flex; flex-direction:column; gap:6px; min-width:0; color:var(--vx-text-secondary); font-size:10px; }
  .effect-control select { width:100%; min-height:36px; padding:0 10px; color:var(--vx-text); background:var(--vx-input-bg); border:1px solid var(--vx-border-strong); border-radius:8px; font:inherit; }
  .effect-control select:disabled { opacity:.5; cursor:not-allowed; }
  .effects-option { display:flex; align-items:flex-start; gap:9px; min-width:0; padding:11px 12px; border:1px solid var(--vx-border); border-radius:9px; background:var(--vx-surface-raised); cursor:pointer; }
  .effects-option input { margin-top:2px; }
  .effects-option span { display:flex; flex-direction:column; gap:4px; }
  .effects-option strong { color:var(--vx-text); font-size:10px; }
  .effects-option small { color:var(--vx-text-muted); font-size:9px; line-height:1.5; }
  @media(max-width:640px) { .effects-heading { flex-direction:column; } .effects-controls,.effects-extra-controls { grid-template-columns:1fr; } }
  @media(prefers-reduced-motion:reduce) { .theme-effects-settings { animation:none; } }
</style>
