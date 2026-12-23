<script lang="ts">
  import { getActiveThemeEffect, themeEffectsState } from "$lib/stores/theme.svelte";

  const particles = Array.from({ length: 24 }, (_, index) => index);
  let activeEffect = $derived(themeEffectsState.enabled ? getActiveThemeEffect() : "none");
</script>

{#if activeEffect !== "none"}
  <div class={`theme-effects-layer effect-${activeEffect} intensity-${themeEffectsState.intensity}`} aria-hidden="true">
    {#each particles as particle}
      <span
        class="theme-particle"
        style={`--particle-x:${(particle * 37) % 100}%; --particle-y:${(particle * 29) % 90}%; --particle-delay:-${((particle * 7) % 31) / 2}s; --particle-duration:${12 + (particle % 9) * 2}s; --particle-size:${3 + (particle % 4)}px; --particle-drift:${(particle % 2 === 0 ? -1 : 1) * (18 + (particle % 6) * 11)}px;`}
      ></span>
    {/each}
  </div>
{/if}

<style>
  .theme-effects-layer {
    position:fixed;
    z-index:0;
    inset:0;
    overflow:hidden;
    pointer-events:none;
    opacity:.18;
    contain:layout paint;
    mix-blend-mode:screen;
  }
  .theme-effects-layer.intensity-low { opacity:.12; }
  .theme-effects-layer.intensity-balanced { opacity:.22; }
  .theme-effects-layer.intensity-high { opacity:.34; }
  .theme-particle {
    position:absolute;
    top:-10vh;
    left:var(--particle-x);
    display:block;
    width:var(--particle-size);
    height:var(--particle-size);
    color:var(--vx-accent);
    opacity:0;
    text-shadow:0 0 8px currentColor;
    animation:vaultix-particle-fall var(--particle-duration) linear var(--particle-delay) infinite;
  }
  .theme-particle::before {
    display:block;
    content:"•";
    font-size:calc(var(--particle-size) * 2.2);
    line-height:1;
  }
  @keyframes vaultix-particle-fall {
    0% { opacity:0; transform:translate3d(0,-4vh,0) rotate(0deg); }
    12% { opacity:.95; }
    88% { opacity:.75; }
    100% { opacity:0; transform:translate3d(var(--particle-drift),112vh,0) rotate(330deg); }
  }
  .effect-snow .theme-particle { color:#fff; filter:drop-shadow(0 0 3px #8fcfff); }
  .effect-snow .theme-particle::before { content:"❄"; font-size:calc(var(--particle-size) * 2.5); }
  .effect-sun-dust .theme-particle { color:#ffd88a; }
  .effect-sun-dust .theme-particle::before { content:"✧"; }
  .effect-petals .theme-particle { color:#ffb5d0; }
  .effect-petals .theme-particle::before { content:"✿"; }
  .effect-leaves .theme-particle { color:#d99a55; }
  .effect-leaves .theme-particle::before { content:"◆"; }
  .effect-embers .theme-particle { color:#ff9864; filter:drop-shadow(0 0 5px #ff4f29); }
  .effect-embers .theme-particle::before { content:"•"; font-size:calc(var(--particle-size) * 3); }
  .effect-sparkles .theme-particle { color:#ffe6a1; }
  .effect-sparkles .theme-particle::before { content:"✦"; }
  .effect-aurora::before {
    position:absolute;
    inset:-30%;
    content:"";
    background:
      radial-gradient(ellipse at 24% 35%,rgba(52,231,190,.2),transparent 42%),
      radial-gradient(ellipse at 72% 28%,rgba(92,143,255,.2),transparent 44%),
      radial-gradient(ellipse at 55% 75%,rgba(177,103,255,.16),transparent 45%);
    filter:blur(42px);
    animation:vaultix-aurora-drift 22s ease-in-out infinite alternate;
  }
  @keyframes vaultix-aurora-drift {
    from { transform:translate3d(-3%,1%,0) rotate(-4deg) scale(.96); }
    to { transform:translate3d(3%,-2%,0) rotate(5deg) scale(1.05); }
  }
  .effect-orbs .theme-particle {
    top:var(--particle-y);
    width:calc(var(--particle-size) * 5);
    height:calc(var(--particle-size) * 5);
    border-radius:50%;
    background:radial-gradient(circle,var(--vx-accent-soft),transparent 70%);
    animation:vaultix-orb-float calc(var(--particle-duration) * 1.5) ease-in-out var(--particle-delay) infinite alternate;
  }
  .effect-orbs .theme-particle::before { content:none; }
  @keyframes vaultix-orb-float {
    from { opacity:.2; transform:translate3d(-14px,-10px,0) scale(.8); }
    to { opacity:.9; transform:translate3d(18px,16px,0) scale(1.35); }
  }
  .effect-matrix .theme-particle { color:#51ef91; font-family:monospace; }
  .effect-matrix .theme-particle::before { content:"01"; font-size:10px; font-weight:800; writing-mode:vertical-rl; }
  .effect-fireflies .theme-particle { color:#dfff9b; filter:drop-shadow(0 0 7px #b8ff6b); }
  .effect-fireflies .theme-particle::before { content:"•"; font-size:calc(var(--particle-size) * 3); }
  .effect-pixel-dust .theme-particle { color:var(--vx-accent); }
  .effect-pixel-dust .theme-particle::before { content:"▪"; }
  .effect-bubbles .theme-particle {
    top:var(--particle-y);
    border:1px solid color-mix(in srgb,var(--vx-accent) 65%,transparent);
    border-radius:50%;
    background:color-mix(in srgb,var(--vx-accent-soft) 50%,transparent);
    animation:vaultix-bubble-float var(--particle-duration) ease-in-out var(--particle-delay) infinite alternate;
  }
  .effect-bubbles .theme-particle::before { content:none; }
  @keyframes vaultix-bubble-float {
    from { opacity:.15; transform:translate3d(-8px,12px,0) scale(.7); }
    to { opacity:.85; transform:translate3d(12px,-16px,0) scale(1.2); }
  }
  .effect-neon .theme-particle { color:var(--vx-accent); filter:drop-shadow(0 0 9px var(--vx-accent)); }
  .effect-neon .theme-particle::before { content:"✧"; }
  @media(prefers-reduced-motion:reduce) {
    .theme-effects-layer { display:none !important; }
  }
</style>
