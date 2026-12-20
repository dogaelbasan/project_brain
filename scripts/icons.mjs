// Writes the app icons in src-tauri/icons from docs/images/logo.svg. Run it with `npm run icons`.
//
// The logo fills its whole square. That suits Windows and Linux, but macOS icons leave a transparent
// margin, so icon.icns is made from a copy of the logo that is placed like the icon body in Apple's
// template: 824 by 824 pixels in the middle of 1024 by 1024.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const root = join(import.meta.dirname, "..");
const logo = join(root, "docs/images/logo.svg");
const icons = join(root, "src-tauri/icons");
const tauri = (...args) =>
  execFileSync(process.execPath, [join(root, "node_modules/@tauri-apps/cli/tauri.js"), ...args], {
    cwd: root,
    // Its output is long; an error still shows it.
    stdio: "pipe",
  });

tauri("icon", logo, "-o", icons);
// The app has no mobile version.
rmSync(join(icons, "android"), { recursive: true, force: true });
rmSync(join(icons, "ios"), { recursive: true, force: true });

const svg = readFileSync(logo, "utf8");
const drawing = svg.slice(svg.indexOf(">") + 1, svg.lastIndexOf("</svg>"));
const viewBox = svg.match(/viewBox="([^"]+)"/)[1];
const padded =
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">` +
  `<svg x="100" y="100" width="824" height="824" viewBox="${viewBox}">${drawing}</svg></svg>`;

const temp = mkdtempSync(join(tmpdir(), "icons-"));
try {
  writeFileSync(join(temp, "macos.svg"), padded);
  tauri("icon", join(temp, "macos.svg"), "-o", join(temp, "out"));
  copyFileSync(join(temp, "out/icon.icns"), join(icons, "icon.icns"));
} finally {
  rmSync(temp, { recursive: true, force: true });
}
console.log("Wrote the icons in src-tauri/icons.");
