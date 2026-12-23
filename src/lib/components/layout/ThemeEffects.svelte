<script lang="ts">
  import { onMount } from "svelte";
  import { getActiveThemeEffect, themeEffectsState, themeState } from "$lib/stores/theme.svelte";

  const particles = Array.from({ length: 32 }, (_, index) => index);
  let activeEffect = $derived(getActiveThemeEffect());
  let showParticles = $derived(themeEffectsState.enabled && activeEffect !== "none");
  // Scanlines и зерно рисуются отдельным overlay-слоем и не зависят от переключателя текстур.
  let needsEffectOverlay = $derived(
    themeEffectsState.enabled && ["grid", "scanlines", "grain"].includes(activeEffect)
  );
  let showLayer = $derived(themeEffectsState.enabled || themeEffectsState.texturesEnabled || themeEffectsState.interactiveEnabled);
  let layerClass = $derived([
    "theme-effects-layer",
    `theme-${themeState.selectedId}`,
    `intensity-${themeEffectsState.intensity}`,
    themeEffectsState.enabled ? `effect-${activeEffect}` : "",
    themeEffectsState.texturesEnabled ? "textures-enabled" : "",
    themeEffectsState.interactiveEnabled ? "interactive-enabled" : ""
  ].filter(Boolean).join(" "));

  let pointerFrame: number | undefined;
  let latestPointer: { x: number; y: number } | undefined;
  let nextRippleId = 0;
  let ripples = $state<Array<{ id: number; x: number; y: number }>>([]);
  const rippleTimers = new Map<number, number>();

  function handleWindowPointerMove(event: PointerEvent): void {
    if (!themeEffectsState.interactiveEnabled || event.pointerType === "touch") return;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    latestPointer = { x: event.clientX, y: event.clientY };
    if (pointerFrame !== undefined) return;
    pointerFrame = window.requestAnimationFrame(() => {
      if (latestPointer) {
        document.documentElement.style.setProperty("--vx-pointer-x", `${latestPointer.x}px`);
        document.documentElement.style.setProperty("--vx-pointer-y", `${latestPointer.y}px`);
      }
      pointerFrame = undefined;
    });
  }

  function handleWindowPointerDown(event: PointerEvent): void {
    if (!themeEffectsState.interactiveEnabled || event.pointerType === "touch") return;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const target = event.target;
    if (!(target instanceof Element) || !target.closest("button:not(:disabled), a, [role='button']")) return;
    const id = ++nextRippleId;
    ripples = [...ripples.slice(-3), { id, x: event.clientX, y: event.clientY }];
    const timeout = window.setTimeout(() => {
      ripples = ripples.filter((ripple) => ripple.id !== id);
      rippleTimers.delete(id);
    }, 760);
    rippleTimers.set(id, timeout);
  }

  onMount(() => {
    window.addEventListener("pointermove", handleWindowPointerMove, { passive: true });
    window.addEventListener("pointerdown", handleWindowPointerDown, { passive: true });
    return () => {
      window.removeEventListener("pointermove", handleWindowPointerMove);
      window.removeEventListener("pointerdown", handleWindowPointerDown);
      if (pointerFrame !== undefined) window.cancelAnimationFrame(pointerFrame);
      for (const timeout of rippleTimers.values()) window.clearTimeout(timeout);
      rippleTimers.clear();
      document.documentElement.style.removeProperty("--vx-pointer-x");
      document.documentElement.style.removeProperty("--vx-pointer-y");
    };
  });
</script>

{#if showLayer}
  <div class={layerClass} aria-hidden="true">
    {#if themeEffectsState.texturesEnabled || needsEffectOverlay}<span class="theme-visual-overlay"></span>{/if}
    {#if themeEffectsState.enabled && activeEffect === "palms"}
      <svg class="theme-palm-silhouette" viewBox="0 0 1600 520" preserveAspectRatio="none" aria-hidden="true">
        <path d="M0 485 C220 435 310 465 475 440 C690 405 790 470 990 435 C1190 402 1370 455 1600 410 V520 H0Z"/>
        <g class="palm-tree">
          <path d="M164 520 C205 390 202 250 174 130" fill="none" stroke="currentColor" stroke-width="18" stroke-linecap="round"/>
          <path d="M174 130 C126 74 78 70 33 94 C82 86 119 104 174 130Z M174 130 C142 62 143 26 165 4 C153 47 161 86 174 130Z M174 130 C199 60 244 30 291 32 C244 47 208 79 174 130Z M174 130 C241 97 278 106 313 138 C262 115 224 119 174 130Z M174 130 C111 143 71 174 49 216 C89 177 129 153 174 130Z" />
        </g>
        <g class="palm-tree second">
          <path d="M1390 520 C1360 405 1372 285 1408 168" fill="none" stroke="currentColor" stroke-width="15" stroke-linecap="round"/>
          <path d="M1408 168 C1350 111 1306 108 1260 132 C1310 122 1355 143 1408 168Z M1408 168 C1387 93 1401 48 1428 22 C1408 74 1409 121 1408 168Z M1408 168 C1441 98 1481 72 1526 83 C1478 89 1441 122 1408 168Z M1408 168 C1470 143 1515 159 1546 190 C1498 168 1456 164 1408 168Z" />
        </g>
      </svg>
    {/if}
    {#if themeEffectsState.interactiveEnabled}
      <span class="theme-cursor-light"></span>
      {#each ripples as ripple (ripple.id)}
        <span class="theme-ripple" style={`left:${ripple.x}px; top:${ripple.y}px;`}></span>
      {/each}
    {/if}
    {#if showParticles}
      {#each particles as particle}
        <span class="theme-particle" style={`--particle-x:${(particle * 37) % 100}%; --particle-y:${(particle * 29) % 90}%; --particle-delay:-${((particle * 7) % 31) / 2}s; --particle-duration:${12 + (particle % 9) * 2}s; --particle-size:${3 + (particle % 4)}px; --particle-drift:${(particle % 2 === 0 ? -1 : 1) * (18 + (particle % 6) * 11)}px;`}></span>
      {/each}
    {/if}
  </div>
{/if}

<style>
  .theme-effects-layer { position:fixed; z-index:0; inset:0; overflow:hidden; pointer-events:none; contain:layout paint; isolation:isolate; }
  .theme-effects-layer.intensity-low { opacity:.18; }
  .theme-effects-layer.intensity-balanced { opacity:.29; }
  .theme-effects-layer.intensity-high { opacity:.43; }
  .theme-visual-overlay { position:absolute; inset:0; opacity:.18; pointer-events:none; background-repeat:no-repeat; transition:opacity 300ms ease; }
  .theme-palm-silhouette { position:absolute; inset:auto 0 0; width:100%; height:58%; color:rgba(12,8,22,.72); opacity:.72; pointer-events:none; }
  .theme-palm-silhouette > path,.theme-palm-silhouette .palm-tree path:not([fill="none"]) { fill:currentColor; }
  .theme-palm-silhouette .second { opacity:.72; }
  .theme-cursor-light { position:absolute; inset:0; opacity:.48; background:radial-gradient(480px circle at var(--vx-pointer-x,50vw) var(--vx-pointer-y,50vh),color-mix(in srgb,var(--vx-accent) 18%,transparent),transparent 72%); mix-blend-mode:screen; }
  .theme-ripple { position:absolute; width:10px; height:10px; margin:-5px 0 0 -5px; border:1px solid color-mix(in srgb,var(--vx-accent) 72%,white); border-radius:50%; box-shadow:0 0 14px var(--vx-accent-soft); animation:vaultix-ripple 680ms cubic-bezier(.12,.72,.32,1) both; }
  @keyframes vaultix-ripple { from { opacity:.75; transform:scale(.3); } to { opacity:0; transform:scale(8); } }
  .theme-particle { position:absolute; top:-10vh; left:var(--particle-x); display:block; width:var(--particle-size); height:var(--particle-size); color:var(--vx-accent); opacity:0; text-shadow:0 0 8px currentColor; animation:vaultix-particle-fall var(--particle-duration) linear var(--particle-delay) infinite; }
  .theme-particle::before { display:block; content:"•"; font-size:calc(var(--particle-size) * 2.2); line-height:1; }
  @keyframes vaultix-particle-fall { 0% { opacity:0; transform:translate3d(0,-4vh,0) rotate(0deg); } 12% { opacity:.95; } 88% { opacity:.75; } 100% { opacity:0; transform:translate3d(var(--particle-drift),112vh,0) rotate(330deg); } }
  .effect-snow .theme-particle { color:#fff; filter:drop-shadow(0 0 3px #8fcfff); }
  .effect-snow .theme-particle::before { content:"❄"; font-size:calc(var(--particle-size) * 2.5); }
  .effect-ice-crystals .theme-particle { color:#c9f1ff; filter:drop-shadow(0 0 5px #7bcfff); }
  .effect-ice-crystals .theme-particle::before { content:"✧"; font-size:calc(var(--particle-size) * 3); }
  .effect-sun-dust .theme-particle { color:#ffd88a; }
  .effect-sun-dust .theme-particle::before { content:"✧"; }
  .effect-petals .theme-particle { color:#ffb5d0; }
  .effect-petals .theme-particle::before { content:"✿"; }
  .effect-butterflies .theme-particle { color:#f6b7e8; filter:drop-shadow(0 0 4px #e6a5ff); }
  .effect-butterflies .theme-particle::before { content:"🦋"; font-size:calc(var(--particle-size) * 2.4); }
  .effect-leaves .theme-particle { color:#d99a55; }
  .effect-leaves .theme-particle::before { content:"🍃"; font-size:calc(var(--particle-size) * 2.2); }
  .effect-embers .theme-particle,.effect-lava .theme-particle { color:#ff9864; filter:drop-shadow(0 0 5px #ff4f29); }
  .effect-embers .theme-particle::before,.effect-lava .theme-particle::before { content:"•"; font-size:calc(var(--particle-size) * 3); }
  .effect-sparkles .theme-particle { color:#ffe6a1; }
  .effect-sparkles .theme-particle::before { content:"✦"; }
  .effect-stars .theme-particle,.effect-galaxy .theme-particle { top:var(--particle-y); color:#e5dcff; animation:vaultix-star-twinkle calc(var(--particle-duration) * .65) ease-in-out var(--particle-delay) infinite alternate; }
  .effect-stars .theme-particle::before,.effect-galaxy .theme-particle::before { content:"✦"; font-size:calc(var(--particle-size) * 2.1); }
  @keyframes vaultix-star-twinkle { from { opacity:.12; transform:translate3d(-7px,4px,0) scale(.65); } to { opacity:.95; transform:translate3d(8px,-7px,0) scale(1.2); } }
  .effect-orbs .theme-particle,.effect-bubbles .theme-particle { top:var(--particle-y); width:calc(var(--particle-size) * 5); height:calc(var(--particle-size) * 5); border:1px solid color-mix(in srgb,var(--vx-accent) 65%,transparent); border-radius:50%; background:radial-gradient(circle,color-mix(in srgb,var(--vx-accent-soft) 60%,transparent),transparent 72%); animation:vaultix-orb-float calc(var(--particle-duration) * 1.5) ease-in-out var(--particle-delay) infinite alternate; }
  .effect-orbs .theme-particle::before,.effect-bubbles .theme-particle::before { content:none; }
  @keyframes vaultix-orb-float { from { opacity:.15; transform:translate3d(-14px,-10px,0) scale(.8); } to { opacity:.9; transform:translate3d(18px,16px,0) scale(1.35); } }
  .effect-fireflies .theme-particle { color:#dfff9b; filter:drop-shadow(0 0 7px #b8ff6b); animation:vaultix-orb-float calc(var(--particle-duration) * 1.4) ease-in-out var(--particle-delay) infinite alternate; }
  .effect-fireflies .theme-particle::before { content:"•"; font-size:calc(var(--particle-size) * 3); }
  .effect-pixel-dust .theme-particle { color:var(--vx-accent); }
  .effect-pixel-dust .theme-particle::before { content:"▪"; }
  .effect-matrix .theme-particle,.effect-rain .theme-particle { color:#51ef91; font-family:monospace; writing-mode:vertical-rl; }
  .effect-matrix .theme-particle::before { content:"01"; font-size:10px; font-weight:800; }
  .effect-rain .theme-particle::before { content:"╎"; font-size:16px; }
  .effect-butterflies .theme-particle { animation-duration:calc(var(--particle-duration) * 1.4); }

  .effect-aurora::before,.effect-galaxy::before,.effect-waves::before,.effect-fog::before,.effect-heat-haze::before,.effect-caustics::before,.effect-gradient::before,.effect-kaleidoscope::before,.effect-sun-rays::before,.effect-lava::before,.effect-glitch::before,.effect-rain::before,.theme-arctic.effect-ice-crystals::before { position:absolute; inset:-28%; content:""; pointer-events:none; }
  .effect-aurora::before { background:radial-gradient(ellipse at 24% 35%,rgba(52,231,190,.2),transparent 42%),radial-gradient(ellipse at 72% 28%,rgba(92,143,255,.2),transparent 44%),radial-gradient(ellipse at 55% 75%,rgba(177,103,255,.16),transparent 45%); filter:blur(42px); animation:vaultix-aurora-drift 22s ease-in-out infinite alternate; }
  @keyframes vaultix-aurora-drift { from { transform:translate3d(-3%,1%,0) rotate(-4deg) scale(.96); } to { transform:translate3d(3%,-2%,0) rotate(5deg) scale(1.05); } }
  .effect-galaxy::before { background:repeating-conic-gradient(from 0deg at 50% 50%,rgba(179,145,255,.11) 0 8deg,transparent 8deg 27deg); mask-image:radial-gradient(ellipse,black 0 25%,transparent 69%); filter:blur(30px); animation:vaultix-galaxy-spin 70s linear infinite; }
  @keyframes vaultix-galaxy-spin { to { transform:rotate(360deg) scale(1.08); } }
  .effect-waves::before { background:repeating-radial-gradient(ellipse at 50% 110%,transparent 0 22px,rgba(103,226,220,.14) 24px 26px,transparent 28px 44px); filter:blur(3px); animation:vaultix-wave-drift 18s ease-in-out infinite alternate; }
  @keyframes vaultix-wave-drift { from { transform:translate3d(-2%,2%,0) scale(1); } to { transform:translate3d(2%,-2%,0) scale(1.08); } }
  .effect-fog::before { background:radial-gradient(ellipse at 20% 72%,rgba(216,157,119,.2),transparent 48%),radial-gradient(ellipse at 78% 64%,rgba(137,117,160,.2),transparent 44%); filter:blur(36px); animation:vaultix-fog-drift 26s ease-in-out infinite alternate; }
  @keyframes vaultix-fog-drift { from { transform:translateX(-4%); opacity:.25; } to { transform:translateX(4%); opacity:.75; } }
  .effect-heat-haze::before { background:repeating-linear-gradient(176deg,transparent 0 18px,rgba(255,178,101,.07) 20px 22px,transparent 24px 38px); filter:blur(8px); animation:vaultix-heat 9s ease-in-out infinite alternate; }
  @keyframes vaultix-heat { from { transform:translate3d(-1%,1%,0) skewY(-.6deg); } to { transform:translate3d(1%,-1%,0) skewY(.6deg); } }
  .effect-caustics::before { background:repeating-radial-gradient(ellipse at 23% 25%,transparent 0 18px,rgba(116,248,236,.12) 20px 22px,transparent 24px 40px),repeating-radial-gradient(ellipse at 74% 68%,transparent 0 26px,rgba(96,205,255,.1) 28px 30px,transparent 32px 52px); filter:blur(5px); animation:vaultix-wave-drift 20s ease-in-out infinite alternate; }
  .effect-gradient::before { background:linear-gradient(115deg,rgba(92,108,255,.08),rgba(255,104,190,.22),rgba(68,214,207,.12),rgba(92,108,255,.08)); background-size:260% 260%; animation:vaultix-gradient-shift 18s ease infinite; }
  @keyframes vaultix-gradient-shift { 0% { background-position:0% 50%; } 50% { background-position:100% 50%; } 100% { background-position:0% 50%; } }
  .effect-kaleidoscope::before { background:repeating-conic-gradient(from 0deg,rgba(255,112,213,.11) 0 12deg,rgba(79,202,255,.08) 12deg 24deg,transparent 24deg 36deg); mask-image:radial-gradient(circle,black 0 15%,transparent 68%); filter:blur(22px); animation:vaultix-galaxy-spin 48s linear infinite; }
  .effect-sun-rays::before { background:repeating-conic-gradient(from 180deg at 50% 45%,rgba(255,212,130,.1) 0 3deg,transparent 3deg 20deg); mask-image:radial-gradient(ellipse at 50% 45%,black 0 20%,transparent 78%); animation:vaultix-ray-breathe 13s ease-in-out infinite alternate; }
  @keyframes vaultix-ray-breathe { to { transform:scale(1.12) rotate(4deg); opacity:.5; } }
  .effect-lava::before { background:radial-gradient(ellipse at 20% 90%,rgba(255,85,25,.24),transparent 38%),radial-gradient(ellipse at 80% 86%,rgba(255,177,48,.18),transparent 32%),linear-gradient(0deg,rgba(255,57,24,.1),transparent 46%); filter:blur(18px); animation:vaultix-lava-flow 14s ease-in-out infinite alternate; }
  @keyframes vaultix-lava-flow { to { transform:translate3d(0,-4%,0) scale(1.05); } }

  /* Текстуры, сетки и тематические силуэты. */
  .textures-enabled .theme-visual-overlay { opacity:.18; }
  .theme-dark-gray .theme-visual-overlay,.theme-industrial .theme-visual-overlay { background-image:repeating-radial-gradient(circle at 20% 30%,rgba(255,255,255,.09) 0 1px,transparent 1px 4px),repeating-linear-gradient(35deg,transparent 0 3px,rgba(255,255,255,.025) 4px 5px); opacity:.11; }
  .theme-white .theme-visual-overlay { background:linear-gradient(180deg,rgba(255,255,255,.48),transparent 52%,rgba(110,150,190,.035)); }
  .theme-gray .theme-visual-overlay { background:linear-gradient(180deg,rgba(255,255,255,.2),transparent 65%,rgba(43,61,86,.08)); }
  .theme-orange .theme-visual-overlay,.theme-summer .theme-visual-overlay { background:radial-gradient(ellipse at 50% 38%,rgba(255,214,136,.2),transparent 55%); }
  .theme-gta6 .theme-visual-overlay { background:linear-gradient(180deg,transparent 48%,rgba(17,9,29,.14) 49%,rgba(17,9,29,.7) 100%),radial-gradient(ellipse at 50% 54%,rgba(255,129,167,.2),transparent 48%),linear-gradient(90deg,transparent 0 9%,rgba(9,8,20,.55) 9% 10%,transparent 10% 90%,rgba(9,8,20,.55) 90% 91%,transparent 91%); }
  .theme-neon .theme-visual-overlay,.theme-sci-fi-future .theme-visual-overlay { background:repeating-linear-gradient(0deg,transparent 0 38px,rgba(0,229,255,.09) 39px 40px),repeating-linear-gradient(90deg,transparent 0 38px,rgba(0,229,255,.09) 39px 40px); opacity:.3; }
  .theme-neon-light .theme-visual-overlay { background:radial-gradient(ellipse at 50% 50%,rgba(0,169,199,.1),transparent 66%); box-shadow:inset 0 0 100px rgba(0,169,199,.12); }
  .theme-glass .theme-visual-overlay,.theme-glass-panel .theme-visual-overlay,.theme-glass-morphism .theme-visual-overlay { background:linear-gradient(125deg,transparent 24%,rgba(255,255,255,.12) 34%,transparent 43%); background-size:220% 100%; animation:vaultix-glass-reflection 16s ease-in-out infinite; }
  @keyframes vaultix-glass-reflection { from { background-position:180% 0; } to { background-position:-80% 0; } }
  .theme-morph .theme-visual-overlay,.theme-psychedelic .theme-visual-overlay { background:radial-gradient(ellipse at 25% 35%,rgba(113,153,255,.12),transparent 32%),radial-gradient(ellipse at 78% 68%,rgba(241,104,213,.1),transparent 30%); filter:blur(24px); animation:vaultix-blob-drift 22s ease-in-out infinite alternate; }
  @keyframes vaultix-blob-drift { to { transform:translate3d(3%,-2%,0) scale(1.08); } }
  .theme-halloween .theme-visual-overlay { background:radial-gradient(ellipse at 16% 90%,rgba(255,114,38,.18),transparent 35%),radial-gradient(ellipse at 82% 84%,rgba(125,67,151,.2),transparent 42%); }
  .theme-christmas .theme-visual-overlay { background:radial-gradient(circle at 8% 2%,#ffd36b 0 2px,transparent 4px),radial-gradient(circle at 28% 2%,#e85b62 0 2px,transparent 4px),radial-gradient(circle at 50% 2%,#ffd36b 0 2px,transparent 4px),radial-gradient(circle at 72% 2%,#e85b62 0 2px,transparent 4px),radial-gradient(circle at 92% 2%,#ffd36b 0 2px,transparent 4px); background-size:100% 32px; }
  .theme-minecraft .theme-visual-overlay,.theme-retro-gaming .theme-visual-overlay { background:repeating-linear-gradient(0deg,transparent 0 15px,rgba(255,255,255,.035) 16px 17px),repeating-linear-gradient(90deg,transparent 0 15px,rgba(255,255,255,.035) 16px 17px); }
  .theme-terraria .theme-visual-overlay { background:radial-gradient(ellipse at 20% 100%,rgba(28,14,12,.35),transparent 40%),radial-gradient(ellipse at 78% 100%,rgba(28,14,12,.3),transparent 46%),linear-gradient(180deg,transparent 72%,rgba(6,18,16,.28)); }
  .theme-cyberpunk-2077 .theme-visual-overlay { background:linear-gradient(180deg,transparent 45%,rgba(5,8,18,.16) 60%,rgba(5,8,18,.55)),repeating-linear-gradient(90deg,transparent 0 42px,rgba(255,43,166,.08) 43px 45px); }
  .theme-retro-gaming .theme-visual-overlay { background:repeating-linear-gradient(0deg,rgba(0,0,0,.14) 0 1px,transparent 1px 4px); opacity:.35; }
  .theme-fantasy-rpg .theme-visual-overlay { background:repeating-linear-gradient(35deg,rgba(224,190,136,.035) 0 2px,transparent 2px 8px),radial-gradient(ellipse at 50% 40%,rgba(221,185,126,.1),transparent 70%); }
  .theme-vaporwave .theme-visual-overlay { background:radial-gradient(ellipse at 50% 42%,rgba(255,116,220,.24),transparent 25%),repeating-linear-gradient(0deg,transparent 0 24px,rgba(255,117,218,.09) 25px 26px); }
  .theme-pastel-dreams .theme-visual-overlay { background:radial-gradient(ellipse at 15% 25%,rgba(255,255,255,.32),transparent 36%),radial-gradient(ellipse at 78% 65%,rgba(192,174,255,.2),transparent 40%); filter:blur(16px); }
  .theme-industrial .theme-visual-overlay { background:radial-gradient(circle at 18px 18px,rgba(255,255,255,.12) 0 2px,transparent 3px),radial-gradient(circle at calc(100% - 18px) 18px,rgba(255,255,255,.12) 0 2px,transparent 3px),repeating-linear-gradient(135deg,transparent 0 10px,rgba(255,255,255,.025) 11px 12px); }
  .theme-nature .theme-visual-overlay,.theme-green .theme-visual-overlay { background:radial-gradient(ellipse at 18% -10%,rgba(24,74,43,.3),transparent 38%),radial-gradient(ellipse at 78% -15%,rgba(24,74,43,.24),transparent 42%); }
  .theme-space .theme-visual-overlay,.theme-galaxy .theme-visual-overlay { background:radial-gradient(circle at 16% 24%,rgba(255,255,255,.65) 0 1px,transparent 2px),radial-gradient(circle at 72% 38%,rgba(195,177,255,.65) 0 1px,transparent 2px),radial-gradient(circle at 42% 78%,rgba(255,255,255,.55) 0 1px,transparent 2px),radial-gradient(circle at 88% 15%,rgba(255,255,255,.45) 0 1px,transparent 2px); }
  .theme-underwater .theme-visual-overlay { background:radial-gradient(ellipse at 50% 0%,rgba(89,226,214,.18),transparent 65%),linear-gradient(120deg,transparent 30%,rgba(129,241,239,.07) 50%,transparent 68%); }
  .theme-desert .theme-visual-overlay { background:linear-gradient(180deg,transparent 65%,rgba(225,174,104,.15)),radial-gradient(ellipse at 52% 92%,rgba(238,181,104,.2),transparent 52%); }
  .theme-arctic .theme-visual-overlay { background:radial-gradient(circle at 10% 12%,rgba(255,255,255,.55) 0 1px,transparent 3px),radial-gradient(circle at 88% 20%,rgba(149,215,255,.4) 0 1px,transparent 3px),linear-gradient(145deg,rgba(255,255,255,.15),transparent 55%); }
  .theme-volcanic .theme-visual-overlay { background:radial-gradient(ellipse at 50% 100%,rgba(255,81,25,.23),transparent 45%),linear-gradient(0deg,rgba(255,68,31,.08),transparent 52%); }
  .theme-sakura .theme-visual-overlay { background:radial-gradient(ellipse at 50% 0%,rgba(255,174,211,.26),transparent 58%),radial-gradient(ellipse at 12% 100%,rgba(235,145,185,.14),transparent 45%); }
  .theme-holographic .theme-visual-overlay { background:linear-gradient(118deg,transparent 15%,rgba(115,242,255,.13) 28%,rgba(196,140,255,.18) 42%,transparent 56%),repeating-linear-gradient(135deg,transparent 0 24px,rgba(155,226,255,.035) 25px 26px); background-size:220% 220%; animation:vaultix-gradient-shift 18s ease infinite; }
  .theme-emerald-luxury .theme-visual-overlay { background:radial-gradient(ellipse at 85% 12%,rgba(216,184,111,.15),transparent 36%),linear-gradient(125deg,transparent 30%,rgba(103,214,165,.08) 52%,transparent 72%); }
  .theme-nebula .theme-visual-overlay { background:radial-gradient(ellipse at 18% 28%,rgba(151,93,224,.22),transparent 44%),radial-gradient(ellipse at 82% 68%,rgba(235,91,177,.17),transparent 48%),radial-gradient(ellipse at 52% 42%,rgba(72,113,220,.12),transparent 55%); filter:blur(20px); }
  .theme-midnight-tokyo .theme-visual-overlay { background:linear-gradient(180deg,transparent 48%,rgba(4,8,20,.48) 100%),repeating-linear-gradient(90deg,transparent 0 46px,rgba(255,94,174,.07) 47px 49px),radial-gradient(ellipse at 50% 0%,rgba(89,130,255,.16),transparent 58%); }
  .theme-rose-gold .theme-visual-overlay { background:radial-gradient(ellipse at 20% 15%,rgba(255,255,255,.5),transparent 42%),linear-gradient(130deg,transparent 35%,rgba(189,128,111,.12) 58%,transparent 78%); }
  .theme-coffee .theme-visual-overlay { background:radial-gradient(ellipse at 50% 0%,rgba(214,167,122,.16),transparent 58%),repeating-linear-gradient(135deg,transparent 0 16px,rgba(255,230,197,.025) 17px 18px); }
  .theme-monochrome .theme-visual-overlay { background:repeating-linear-gradient(0deg,transparent 0 28px,rgba(255,255,255,.035) 29px 30px),linear-gradient(135deg,rgba(255,255,255,.06),transparent 48%); }
  .theme-minimalist .theme-visual-overlay,.theme-high-contrast .theme-visual-overlay { display:none; }

  .effect-grid .theme-particle::before { content:"+"; color:var(--vx-accent); font-size:12px; }
  .effect-neon .theme-particle { color:var(--vx-accent); filter:drop-shadow(0 0 9px var(--vx-accent)); }
  .effect-neon .theme-particle::before { content:"✧"; }
  .effect-palms .theme-particle::before { content:"✦"; color:#ffadad; }
  .effect-clouds .theme-particle { top:var(--particle-y); width:calc(var(--particle-size) * 12); height:calc(var(--particle-size) * 6); border-radius:50%; background:rgba(255,255,255,.12); filter:blur(12px); animation:vaultix-orb-float calc(var(--particle-duration) * 1.7) ease-in-out var(--particle-delay) infinite alternate; }
  .effect-clouds .theme-particle::before,.effect-scanlines .theme-particle,.effect-fog .theme-particle { display:none; }
  .effect-runes .theme-particle::before { content:"ᚠ"; font-size:calc(var(--particle-size) * 2); color:#d9c08e; }
  .effect-heat-haze .theme-particle { color:#ffbd78; }
  .effect-lava .theme-particle::before { content:"◆"; }


  .effect-rain::before {
    background:repeating-linear-gradient(102deg,transparent 0 16px,rgba(96,214,255,.1) 17px 18px,transparent 19px 27px);
    animation:vaultix-rain-sweep 8s linear infinite;
  }
  @keyframes vaultix-rain-sweep { to { transform:translate3d(-3%,5%,0); } }
  .effect-glitch::before {
    background:repeating-linear-gradient(0deg,transparent 0 7px,rgba(255,48,154,.09) 8px 9px,transparent 10px 19px);
    animation:vaultix-glitch 3.5s steps(2,end) infinite;
  }
  @keyframes vaultix-glitch {
    0%,88%,100% { transform:translateX(0); clip-path:inset(0); opacity:.5; }
    90% { transform:translateX(1.2%); clip-path:inset(12% 0 63%); opacity:.9; }
    93% { transform:translateX(-.8%); clip-path:inset(58% 0 19%); opacity:.7; }
    96% { transform:translateX(.4%); clip-path:inset(35% 0 42%); opacity:.8; }
  }
  .theme-arctic.effect-ice-crystals::before {
    background:radial-gradient(ellipse at 26% 24%,rgba(85,230,215,.18),transparent 44%),radial-gradient(ellipse at 76% 34%,rgba(112,171,255,.2),transparent 45%);
    filter:blur(32px);
    animation:vaultix-aurora-drift 24s ease-in-out infinite alternate;
  }
  .effect-grid .theme-visual-overlay {
    display:block;
    background:repeating-linear-gradient(0deg,transparent 0 36px,color-mix(in srgb,var(--vx-accent) 13%,transparent) 37px 38px),repeating-linear-gradient(90deg,transparent 0 36px,color-mix(in srgb,var(--vx-accent) 13%,transparent) 37px 38px);
  }
  .effect-scanlines .theme-visual-overlay { display:block; background:repeating-linear-gradient(0deg,rgba(0,0,0,.16) 0 1px,transparent 1px 4px); opacity:.4; }
  .effect-grain .theme-visual-overlay { display:block; background-image:repeating-radial-gradient(circle at 35% 45%,rgba(255,255,255,.08) 0 1px,transparent 1px 4px); opacity:.12; }
  .theme-underwater .theme-particle {
    top:var(--particle-y);
    width:calc(var(--particle-size) * 4);
    height:calc(var(--particle-size) * 4);
    border:1px solid rgba(160,247,241,.45);
    border-radius:50%;
    background:radial-gradient(circle at 35% 30%,rgba(255,255,255,.28),rgba(80,203,214,.04) 62%,transparent 74%);
    animation:vaultix-orb-float calc(var(--particle-duration) * 1.7) ease-in-out var(--particle-delay) infinite alternate;
  }
  .theme-underwater .theme-particle::before { content:none; }
  .theme-summer .theme-visual-overlay {
    background:radial-gradient(circle at 38% 36%,rgba(255,255,235,.36) 0 2px,rgba(255,220,148,.18) 3px 18px,transparent 76px),radial-gradient(ellipse at 50% 45%,rgba(255,208,120,.18),transparent 52%);
  }
  .theme-winter .theme-visual-overlay {
    background:radial-gradient(ellipse at 0% 0%,rgba(255,255,255,.36),transparent 35%),radial-gradient(ellipse at 100% 100%,rgba(130,193,244,.12),transparent 42%),linear-gradient(135deg,rgba(255,255,255,.1),transparent 56%);
  }

  @media(prefers-reduced-motion:reduce) {
    /* Статичные текстуры остаются видимыми, а движение и частицы отключаются. */
    .theme-effects-layer { opacity:.14 !important; }
    .theme-particle,.theme-ripple { display:none !important; }
    .theme-effects-layer::before,.theme-visual-overlay,.theme-cursor-light {
      animation:none !important;
      transition:none !important;
    }
  }
</style>
