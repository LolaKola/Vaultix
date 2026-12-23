// Единый каталог тем. Палитры не зависят от компонентов или бизнес-логики.
export type ThemeGroup =
  | "Базовые"
  | "Градиенты"
  | "Стилевые"
  | "Сезонные"
  | "Игровые"
  | "Дополнительные";

export type ThemeDefinition = {
  id: string;
  name: string;
  group: ThemeGroup;
  mode: "light" | "dark";
  background: string;
  sidebar: string;
  surface: string;
  raised: string;
  accent: string;
  accentHover: string;
  text: string;
  secondary: string;
  muted: string;
  gradient?: string;
  effect?: "glass" | "neon" | "morph" | "psychedelic";
};

const palette = (
  id: string, name: string, group: ThemeGroup, mode: "light" | "dark",
  background: string, surface: string, accent: string, text: string,
  secondary: string, gradient?: string,
  effect?: ThemeDefinition["effect"]
): ThemeDefinition => {
  const light = mode === "light";
  return {
    id, name, group, mode, background,
    sidebar: light ? "#e8edf5" : "#101521",
    surface, raised: light ? "#ffffff" : "#222c40",
    accent, accentHover: accent,
    text, secondary,
    muted: light ? "#66748a" : "#8291aa",
    gradient, effect
  };
};

export const THEME_GROUPS: readonly ("Все темы" | ThemeGroup)[] = [
  "Все темы", "Базовые", "Градиенты", "Стилевые", "Сезонные", "Игровые", "Дополнительные"
];

export const THEMES: readonly ThemeDefinition[] = [
  // Базовые цвета — 10.
  palette("white","White","Базовые","light","#f3f6fb","#ffffff","#3269c8","#172235","#53627a"),
  palette("black","Black","Базовые","dark","#101114","#191b20","#a6b8d4","#f5f6f8","#a3a9b5"),
  palette("gray","Gray","Базовые","light","#e8ebef","#f4f5f7","#64748b","#202832","#596575"),
  palette("dark-gray","Dark-Gray","Базовые","dark","#24272d","#30343c","#aab4c2","#f1f3f6","#b2bac5"),
  palette("max-black","Max Black","Базовые","dark","#000000","#090909","#f4f4f5","#ffffff","#b8b8bc"),
  palette("green","Green","Базовые","dark","#0d1d17","#14291f","#45d69a","#e9fff4","#a2c9b4"),
  palette("red","Red","Базовые","dark","#211115","#30181e","#ff6376","#fff0f1","#d3aab0","linear-gradient(135deg,#210d12 0%,#4a151f 58%,#8b2936 100%)"),
  palette("orange","Orange","Базовые","dark","#21170e","#302113","#ff9d45","#fff5e9","#d8b99b"),
  palette("purple","Purple","Базовые","dark","#171226","#241a39","#ad8aff","#f7f0ff","#c0b1dc"),
  palette("pink","Pink","Базовые","light","#fff0f6","#fff9fc","#d94f91","#35182a","#86556f"),

  // Градиентные темы — 5.
  palette("blue-purple-gradient","Blue-Purple Gradient","Градиенты","dark","#11132b","#1c2040","#9c8cff","#f5f2ff","#b9b5dc","linear-gradient(135deg,#101b3e 0%,#35215a 52%,#152b4b 100%)"),
  palette("sunset-gradient","Sunset Gradient","Градиенты","dark","#2a1722","#38202b","#ff956f","#fff2ed","#dfb5b0","linear-gradient(135deg,#4c2945 0%,#a64d55 48%,#e58b55 100%)"),
  palette("ocean-gradient","Ocean Gradient","Градиенты","dark","#09232b","#10313a","#4ed9d0","#e8fffc","#a6d2d0","linear-gradient(135deg,#092a48 0%,#087c83 55%,#173e49 100%)"),
  palette("fire-gradient","Fire Gradient","Градиенты","dark","#260f0b","#38170e","#ff9b45","#fff4e9","#e0b39a","linear-gradient(135deg,#4a1114 0%,#a52c18 52%,#e87528 100%)"),
  palette("aurora-gradient","Aurora Gradient","Градиенты","dark","#0b1c27","#142a37","#78e4c2","#edfff9","#add8d1","linear-gradient(135deg,#102d48 0%,#24456c 38%,#285c55 72%,#34294f 100%)"),

  // Стилевые темы — 8.
  palette("neon","Neon","Стилевые","dark","#090e19","#111a2a","#00e5ff","#e7fcff","#8fbac8",undefined,"neon"),
  palette("neon-light","Neon Light","Стилевые","light","#f0fbff","#ffffff","#00a9c7","#092b37","#426a78",undefined,"neon"),
  palette("morph","Morph","Стилевые","dark","#202535","#252d40","#9bb5e8","#f0f4ff","#b6c0d5",undefined,"morph"),
  palette("glass","Glass","Стилевые","dark","#101a2b","#1a2a40","#8ec5ff","#f2f8ff","#b5c7dc",undefined,"glass"),
  palette("glass-panel","Glass Panel","Стилевые","light","#dce8f4","#edf4fb","#477eb9","#1b2d42","#526b84",undefined,"glass"),
  palette("glass-morphism","Glass Morphism","Стилевые","dark","#17142d","#292143","#c4a2ff","#fbf7ff","#c4b8db","linear-gradient(135deg,#24264b,#49345b 55%,#17465a)","glass"),
  palette("psychedelic","Psychedelic","Стилевые","dark","#1b1030","#291840","#ff65c3","#fff1ff","#d7b6dc","linear-gradient(135deg,#3c1d69,#7a236a 48%,#174f66)","psychedelic"),
  palette("holographic","Holographic","Стилевые","dark","#111b2b","#1c2a42","#83f3ff","#f1fdff","#b5d5e0","linear-gradient(125deg,#142c48 0%,#4c3970 42%,#236b72 72%,#142c48 100%)","glass"),

  // Сезонные и праздничные темы — 7.
  palette("summer","Summer","Сезонные","light","#fff7df","#fffdf4","#ed9b2e","#332510","#78613b","linear-gradient(135deg,#fff2b8,#ffe0aa 55%,#d7f4e5)"),
  palette("winter","Winter","Сезонные","light","#eaf5ff","#f8fcff","#398bd5","#172c43","#58748d","linear-gradient(135deg,#e4f5ff,#d9e9ff 55%,#f8fcff)"),
  palette("halloween","Halloween","Сезонные","dark","#1b1110","#2a1915","#ff842d","#fff3e8","#c9a995","linear-gradient(135deg,#251218,#4a2015 58%,#21182c)"),
  palette("christmas","Christmas","Сезонные","dark","#10221d","#193229","#e85b62","#f3fff8","#b6d0c0","linear-gradient(135deg,#15372e,#54232b)"),
  palette("spring","Spring","Сезонные","light","#f2f7ed","#fbfff8","#76a96a","#233321","#62785d","linear-gradient(135deg,#e7f3dc,#f8e7ef 55%,#e1f0f7)"),
  palette("sakura","Sakura","Сезонные","light","#fff0f6","#fff8fb","#d95f9b","#3a1c30","#91627c","linear-gradient(135deg,#ffe4ef 0%,#f8cce0 52%,#e5eaff 100%)"),
  palette("autumn","Autumn","Сезонные","dark","#241a13","#35271b","#d9944f","#fff4e7","#d0b99e","linear-gradient(135deg,#4a2c1d,#75462b 55%,#3a3322)"),

  // Игровые темы — 7.
  palette("minecraft","Minecraft Style","Игровые","dark","#1a2117","#263020","#8fca52","#f4ffe9","#b5c69e", "linear-gradient(135deg,#253b24,#4e6334 55%,#4a3825)"),
  palette("terraria","Terraria Style","Игровые","dark","#10251f","#19372b","#58d28b","#edfff3","#a7d0b4","linear-gradient(135deg,#163b43,#27684b 55%,#344a36)"),
  palette("gta6","GTA6 Style","Игровые","dark","#171a2b","#22263b","#ff7eaa","#fff2f7","#cbb2c0","linear-gradient(135deg,#172a49,#493052 55%,#b44e64)"),
  palette("cyberpunk-2077","Cyberpunk 2077","Игровые","dark","#160e20","#25152d","#f7e84a","#fffbe2","#d5cda0","linear-gradient(135deg,#21102c,#5b174d 50%,#163a50)","neon"),
  palette("retro-gaming","Retro Gaming (8-bit)","Игровые","dark","#171329","#241e3e","#f2d35c","#fff9df","#c8bedc",undefined,"morph"),
  palette("fantasy-rpg","Fantasy RPG","Игровые","dark","#1d1921","#2b2530","#d6ae78","#fff7e9","#c8b8a4","linear-gradient(135deg,#2e2630,#4d3b32 55%,#243c37)"),
  palette("sci-fi-future","Sci-Fi Future","Игровые","dark","#091827","#11263a","#46c9ff","#e9f9ff","#9ec5dc","linear-gradient(135deg,#0b2944,#123c57 55%,#22244c)","neon"),

  // Дополнительные — 22: атмосферные темы и классические палитры.
  palette("matrix","Matrix","Дополнительные","dark","#020b06","#07150c","#2bff78","#e4ffe9","#86bd98","linear-gradient(135deg,#020b06,#0b2613)","neon"),
  palette("vaporwave","Vaporwave","Дополнительные","dark","#1c1431","#2a1e46","#ff86d9","#fff0ff","#cbb0e0","linear-gradient(135deg,#30205d,#6a367d 55%,#286b83)"),
  palette("minimalist","Minimalist","Дополнительные","light","#f5f5f2","#ffffff","#555d68","#1e2329","#626a73"),
  palette("high-contrast","High Contrast","Дополнительные","dark","#000000","#080808","#ffff00","#ffffff","#eeeeaa"),
  palette("pastel-dreams","Pastel Dreams","Дополнительные","light","#f5efff","#fffaff","#9b79d8","#302642","#75658d","linear-gradient(135deg,#f5eaff,#e4f2ff 55%,#ffeaf1)"),
  palette("industrial","Industrial","Дополнительные","dark","#1b2025","#292f35","#d3a45d","#f2f1ec","#b5b6b4","linear-gradient(135deg,#242b31,#343b3d)"),
  palette("nature","Nature","Дополнительные","light","#edf4e9","#f8fcf5","#4d8c61","#203528","#5e7867","linear-gradient(135deg,#e2efdc,#e5f2e8 55%,#f4ead8)"),
  palette("nord","Nord","Дополнительные","dark","#242d3b","#2e3949","#88c0d0","#eceff4","#bac6d5"),
  palette("dracula","Dracula","Дополнительные","dark","#211f2b","#2b2938","#bd93f9","#f8f8f2","#c4c1d3"),
  palette("solarized","Solarized","Дополнительные","light","#fdf6e3","#fffaf0","#268bd2","#34424b","#657b83"),
  palette("space","Space","Дополнительные","dark","#070b1e","#101833","#9aabff","#eff2ff","#a9b5df","linear-gradient(145deg,#050816 0%,#101a3c 52%,#241946 100%)"),
  palette("underwater","Underwater","Дополнительные","dark","#062a3b","#0b3b50","#57e2d3","#e8fffb","#9fd5d3","linear-gradient(145deg,#062a3b 0%,#07516a 58%,#123a5a 100%)"),
  palette("desert","Desert","Дополнительные","dark","#352719","#4a3422","#e5b66b","#fff4df","#d5bd97","linear-gradient(145deg,#44301d 0%,#8b5c32 58%,#c58d50 100%)"),
  palette("arctic","Arctic","Дополнительные","light","#eaf6ff","#f7fcff","#5aa6d8","#172c43","#58748d","linear-gradient(145deg,#d6efff 0%,#eff8ff 56%,#dceaff 100%)"),
  palette("volcanic","Volcanic","Дополнительные","dark","#160907","#2c120d","#ff6b35","#fff0e8","#d9a18a","linear-gradient(145deg,#120706 0%,#4b160e 56%,#8a2c12 100%)"),
  palette("galaxy","Galaxy","Дополнительные","dark","#090817","#17122b","#be8cff","#f8f1ff","#c3b2df","linear-gradient(145deg,#090817 0%,#21143e 54%,#3c1c54 100%)"),
  palette("emerald-luxury","Emerald Luxury","Дополнительные","dark","#071d19","#102c25","#69d6a5","#effff7","#a8d1bd","linear-gradient(135deg,#09251e 0%,#174b3a 54%,#8c7041 100%)"),
  palette("nebula","Nebula","Дополнительные","dark","#0d0a20","#1b1534","#c18cff","#faf2ff","#c9b8e4","linear-gradient(135deg,#0d0a20 0%,#39205b 48%,#762f68 100%)"),
  palette("midnight-tokyo","Midnight Tokyo","Дополнительные","dark","#0b1222","#151f35","#ff5eae","#fff1fa","#b9c5df","linear-gradient(135deg,#101a35 0%,#35204c 52%,#8c315e 100%)"),
  palette("rose-gold","Rose Gold","Дополнительные","light","#f7edf0","#fff8f8","#bd806f","#35252a","#82666b","linear-gradient(135deg,#f6e5e5 0%,#e8c5bd 54%,#f8e8d9 100%)"),
  palette("coffee","Coffee","Дополнительные","dark","#211812","#30231b","#d6a77a","#fff5e9","#cdb39d","linear-gradient(135deg,#241811 0%,#513525 55%,#7b573d 100%)"),
  palette("monochrome","Monochrome","Дополнительные","dark","#111315","#1c2024","#d4d8dc","#f5f6f7","#a9b0b7","linear-gradient(135deg,#111315 0%,#30363d 52%,#171a1e 100%)")
];

export const DEFAULT_THEME_ID = "black";

export function getTheme(themeId: string): ThemeDefinition {
  return THEMES.find((theme) => theme.id === themeId)
    ?? THEMES.find((theme) => theme.id === DEFAULT_THEME_ID)!;
}

export function colorWithAlpha(hex: string, alpha: number): string {
  const value = hex.replace("#", "");
  const normalized = value.length === 3
    ? value.split("").map((part) => part + part).join("")
    : value;
  const number = Number.parseInt(normalized, 16);
  const red = (number >> 16) & 255;
  const green = (number >> 8) & 255;
  const blue = number & 255;
  return `rgba(${red}, ${green}, ${blue}, ${alpha})`;
}
