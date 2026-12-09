import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

export default defineConfig(({ mode }) => ({
  // The web version can live in a subfolder (GitHub Pages): every path is relative.
  base: mode === "web" ? "./" : "/",
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 5173, strictPort: true, proxy: { "/api": "http://127.0.0.1:8787" } },
  build: { target: "es2021", outDir: "dist", emptyOutDir: true },
}));
