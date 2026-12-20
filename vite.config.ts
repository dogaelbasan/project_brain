import { defineConfig, normalizePath } from "vite";
import react from "@vitejs/plugin-react";

// The full path, because the repository folder usually has the same name.
const brain = normalizePath(`${import.meta.dirname}/project_brain/`);

// Settings from https://v2.tauri.app/start/frontend/vite/
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: [
        "**/src-tauri/**",
        "**/crates/**",
        "**/target/**",
        (path: string) => normalizePath(path).startsWith(brain),
      ],
    },
  },
});
