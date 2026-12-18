import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Settings from https://v2.tauri.app/start/frontend/vite/
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**", "**/crates/**", "**/target/**", "**/project_brain/**"],
    },
  },
});
