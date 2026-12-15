import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

export default defineConfig({
  base: "./",
  plugins: [svelte()],
  worker: { format: "es" },
  server: { fs: { allow: ["../.."] } },
  build: { chunkSizeWarningLimit: 1024 },
});
