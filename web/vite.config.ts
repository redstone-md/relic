import path from "node:path";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

const daemon = process.env.RELIC_DEV_API ?? "http://127.0.0.1:8080";

const ART = path.resolve(__dirname, "../crates/launcher-client/assets/art");

export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: {
      "@": path.resolve(__dirname, "./src"),
      // The launcher's landscapes; the panel shows the same ones.
      "@art": ART,
    },
  },
  build: {
    // The daemon's content policy takes fonts as files, not as `data:`.
    assetsInlineLimit: (file) => (file.endsWith(".woff2") ? false : undefined),
    outDir: "dist",
    emptyOutDir: true,
    assetsDir: "assets",
  },
  server: {
    fs: { allow: [__dirname, ART] },
    proxy: {
      // The daemon compares Origin with Host, so the Host header of the
      // browser has to survive the proxy.
      "/api": { target: daemon, changeOrigin: false, ws: true },
    },
  },
});
