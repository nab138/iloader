import { defineConfig } from "vite";
import path from "path";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  clearScreen: false,
  plugins: [
    react(),
    tailwindcss(),
    {
      name: "watch-wasm",
      enforce: "post",
      handleHotUpdate({ file, server }) {
        if (file.endsWith(".wasm") || file.includes("/wasm/")) {
          server.ws.send({ type: "full-reload", path: "*" });
        }
      },
    },
  ],
  resolve: {
    alias: {
      "iloader-wasm": path.resolve(__dirname, "./wasm"),
      "@": path.resolve(__dirname, "./src"),
    },
  },
  server: {
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,

    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
  envPrefix: ["VITE_", "TAURI_ENV_*"],
  build: {
    target: "es2022",
    minify: !process.env.TAURI_ENV_DEBUG ? "esbuild" : false,
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
  },
  optimizeDeps: {
    exclude: ["./wasm/iloader.js"],
  },
  define: {
    __APP_VERSION__: JSON.stringify(process.env.npm_package_version),
    __TAURI_BUILD__: JSON.stringify(process.env.TAURI_ENV_PLATFORM !== undefined),
  },
});
