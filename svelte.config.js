// Tauri не использует Node.js SSR, поэтому приложение работает в SPA-режиме.
import adapter from "@sveltejs/adapter-static";
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

/** @type {import('@sveltejs/kit').Config} */
const config = {
  preprocess: vitePreprocess(),
  // Предупреждение появляется внутри сгенерированного SvelteKit root, а не в коде приложения.
  // Фильтруем только эту комбинацию; предупреждения в наших .svelte-файлах остаются видимыми.
  compilerOptions: {
    warningFilter: (warning) => {
      const filename = warning.filename?.replaceAll("\\", "/") ?? "";
      const generatedRoot = filename.endsWith(".svelte-kit/generated/root.svelte");

      return !(warning.code === "const_tag_deprecated" && generatedRoot);
    }
  },
  kit: {
    adapter: adapter({
      fallback: "index.html"
    })
  }
};

export default config;
