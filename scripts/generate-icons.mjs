// Generates the Voltex brand assets (SVG marks + Tauri app icons).
// The mark is an original lightning-cut "V" — no Mojang/Microsoft artwork.
import sharp from "sharp";
import { mkdirSync, writeFileSync } from "node:fs";

const OUT_BRAND = "src/assets/brand";
mkdirSync(OUT_BRAND, { recursive: true });
mkdirSync("tmp", { recursive: true });

const GRADIENT = `
    <linearGradient id="voltexGradient" x1="0.05" y1="0" x2="0.95" y2="1">
      <stop offset="0" stop-color="#7C3AED"/>
      <stop offset="1" stop-color="#22D3EE"/>
    </linearGradient>`;

const BOLT_PATH =
  "M 262 196 L 430 196 L 512 566 L 594 196 L 762 196 L 542 846 L 482 846 Z";
const SLIT = `<rect x="484" y="470" width="56" height="420" transform="rotate(19 512 680)" fill="#000" mask="none"/>`;

// --- Flat mark, transparent background (used inside the app UI) ------------
const markSvg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024" role="img" aria-label="Voltex">
  <defs>${GRADIENT}
    <mask id="voltexSlit">
      <rect width="1024" height="1024" fill="#ffffff"/>
      ${SLIT}
    </mask>
  </defs>
  <path fill="url(#voltexGradient)" mask="url(#voltexSlit)" d="${BOLT_PATH}"/>
</svg>
`;

// --- App icon: mark on a rounded dark tile --------------------------------
const iconSvg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024" role="img" aria-label="Voltex Launcher">
  <defs>${GRADIENT}
    <linearGradient id="voltexTile" x1="0" y1="0" x2="0.4" y2="1">
      <stop offset="0" stop-color="#1B2140"/>
      <stop offset="1" stop-color="#0D0F1A"/>
    </linearGradient>
    <filter id="voltexGlow" x="-30%" y="-30%" width="160%" height="160%">
      <feGaussianBlur stdDeviation="26" result="blur"/>
      <feMerge><feMergeNode in="blur"/><feMergeNode in="SourceGraphic"/></feMerge>
    </filter>
    <mask id="voltexSlit">
      <rect width="1024" height="1024" fill="#ffffff"/>
      ${SLIT}
    </mask>
  </defs>
  <rect width="1024" height="1024" rx="230" fill="url(#voltexTile)"/>
  <g filter="url(#voltexGlow)">
    <path fill="url(#voltexGradient)" mask="url(#voltexSlit)" d="${BOLT_PATH}"/>
  </g>
</svg>
`;

writeFileSync(`${OUT_BRAND}/voltex-mark.svg`, markSvg);
writeFileSync(`${OUT_BRAND}/voltex-icon.svg`, iconSvg);

const iconPng = Buffer.from(iconSvg);
await sharp(iconPng).resize(1024, 1024).png().toFile("tmp/app-icon.png");
await sharp(iconPng).resize(512, 512).png().toFile("tmp/app-icon-512.png");

// Preview strip for documentation
await sharp({ create: { width: 1024, height: 1024, channels: 4, background: "#0D0F1A" } })
  .composite([{ input: Buffer.from(iconSvg), left: 0, top: 0 }])
  .png()
  .toFile("tmp/app-icon-preview.png");

console.log("brand assets written to", OUT_BRAND);
