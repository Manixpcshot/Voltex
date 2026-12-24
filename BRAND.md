# Voltex — brand & interface guide

> **Voltex Launcher** is an unofficial, open-source Minecraft launcher.
> It is **not** affiliated with, endorsed by or connected to Mojang Studios or
> Microsoft. No official Mojang or Microsoft artwork, logo or screenshot is used
> anywhere in this project. Every visual asset here was drawn for Voltex.

---

## 1. Positioning

| | |
|---|---|
| Name | Voltex Launcher |
| Short name | Voltex |
| Tagline (EN) | Unofficial Minecraft launcher |
| Tagline (FA) | لانچر غیررسمی ماینکرفت |
| Personality | Fast, precise, technical, quietly confident — a tool for people who know what they are doing |
| Primary language | English |
| Secondary language | Persian (فارسی), full RTL |

The name comes from *volt* (electric, fast) + *vertex*. The mark is a **V split
by a lightning cut**, which is exactly how the product behaves: one clean
surface, one sharp action.

---

## 2. Colour

All tokens live in [`src/styles/theme.css`](src/styles/theme.css) as CSS custom
properties. Never hard-code a hex value in a component.

| Token | Hex | Usage |
|---|---|---|
| `--bg` | `#0D0F1A` | App background |
| `--surface` | `#161A2B` | Cards, sidebar |
| `--surface-2` | `#1B2140` | Raised elements, gradients |
| `--primary` | `#7C3AED` | Brand violet, active states, PLAY glow |
| `--accent` | `#22D3EE` | Brand cyan, progress, highlights, focus |
| `--text` | `#F1F5F9` | Primary text |
| `--muted` | `#94A3B8` | Secondary text, labels |
| `--success` | `#34D399` | Verified / installed |
| `--warning` | `#FBBF24` | Legal disclaimers, cautions |
| `--danger` | `#F87171` | Errors, cancel |

Derived values:

```css
--gradient-brand: linear-gradient(135deg, #7C3AED 0%, #22D3EE 100%);
--border: rgba(148, 163, 184, 0.12);
--shadow-glow-primary: 0 0 0 1px rgba(124,58,237,.28), 0 22px 55px -22px rgba(124,58,237,.85);
```

**Rules**

- Violet is the brand, cyan is the signal. Cyan never fills a large area on its own.
- Glow is reserved for the primary action (PLAY / INSTALL) and the progress bar.
- Text contrast on `--surface` must stay at or above WCAG AA (4.5:1). `--muted`
  is the lightest grey allowed for body copy.

---

## 3. Typography

Fonts are **bundled as files inside the application** (`@fontsource` packages,
woff2 + woff) — the launcher never fetches a font at runtime.

| Role | Family | Weights | Notes |
|---|---|---|---|
| Display / headings | **Space Grotesk** | 500 · 600 · 700 | Tight tracking (`-0.01em`), used for version ids and the PLAY label |
| Body / UI | **Inter** | 400 · 500 · 600 | 14.5px base, 1.55 line-height |
| Persian | **Vazirmatn** | 400 · 500 · 700 | Automatically replaces Space Grotesk + Inter in RTL |

```css
:root          { --font-display: "Space Grotesk", "Vazirmatn", sans-serif;
                 --font-body:    "Inter", "Vazirmatn", sans-serif; }
[dir="rtl"]    { --font-display: "Vazirmatn", "Space Grotesk", sans-serif;
                 --font-body:    "Vazirmatn", "Inter", sans-serif; }
```

Technical strings (file names, paths, logs) use the monospace stack so checksums
and paths line up.

---

## 4. Logo

Files:

- `src/assets/brand/voltex-mark.svg` — flat mark, transparent background
- `src/assets/brand/voltex-icon.svg` — mark on the rounded dark tile (app icon source)
- Generated: `src-tauri/icons/*` (png / ico / icns) via `npm run icons`

Construction:

- Single path: `M 262 196 L 430 196 L 512 566 L 594 196 L 762 196 L 542 846 L 482 846 Z`
- A 56×420 rectangle rotated 19° masks a diagonal cut through the lower right
  arm — that cut is the "lightning". Keep the angle between 15° and 22°.
- Fill is always `--gradient-brand` (`#7C3AED → #22D3EE`), top-left to bottom-right.
- Clear space: at least 25% of the mark height on every side.
- Minimum size: 16px. Below that, use the tile version.

**Don't**

- Don't recolour the gradient, add outlines, or rotate the mark.
- Don't place it on a busy photo.
- Don't combine it with any Minecraft / Mojang / Microsoft logo.

---

## 5. Layout

| Token | Value |
|---|---|
| Corner radius | `12px` (`--radius`) for controls and cards, `18px` (`--radius-lg`) for panels, `26px` for the hero |
| Sidebar | `248px`, collapses to an icon rail at `≤1080px` |
| Page padding | `30px` inline |
| Vertical rhythm | `18px` between sections, `8px` between rows |
| Grid | 1 column of content; stat tiles use `repeat(auto-fit, minmax(190px, 1fr))` |

Sidebar structure:

1. Brand lockup (icon + wordmark + tagline)
2. Section label → *Play*: Home, Versions
3. Section label → *Launcher*: Settings, About
4. Footer: language switch (EN / FA) + version

---

## 6. Components

### The PLAY button

The single most important element of the product.

- 148px circle, conic violet→cyan ring (`::before`), dark radial core (`::after`)
- Label in Space Grotesk 700, uppercase, `0.18em` tracking, small sub-label below
  showing the selected version or the live percentage
- Glow: `--shadow-glow-primary` at rest, doubled cyan+violet drop shadow on hover
- While installing: the ring rotates slowly (`spin 2.4s`) and the label switches
  to INSTALLING
- States: `install` → `installing` → `play` (installed)

### Progress

- Track 10px, radius 999px, fill `--gradient-brand` with a moving shimmer
- Percentage in gradient-clipped display type, 26px
- Stage chips below the bar: pending (muted) → active (violet) → done (green)
- Current file name in monospace, truncated, never wrapping

### Log console

Dark inset panel (`rgba(10,12,22,.85)`), monospace 11.5px, colour-coded levels
(`info` muted, `success` green, `warn` amber, `error` red), auto-scrolls.

### Cards & rows

Cards use `--gradient-surface` and a 1px `--border`. Interactive rows lift the
border to `rgba(124,58,237,.32)` on hover; the selected row gets a violet→cyan
tint and a violet border.

---

## 7. Motion

| Interaction | Duration | Easing |
|---|---|---|
| Hover / colour | 180ms | `cubic-bezier(.22,1,.36,1)` |
| Progress fill | 160ms linear | — |
| Toast entry | 240ms | `cubic-bezier(.22,1,.36,1)` |
| Spinner / shimmer | 0.8s / 1.8s | linear, infinite |

Everything respects `prefers-reduced-motion: reduce`.

---

## 8. Persian / RTL

- Switching language sets `<html lang="fa" dir="rtl">` — the whole layout mirrors
  through CSS logical properties (`margin-inline-start`, `border-inline-end`,
  `inset-inline-start`). Never use `left` / `right` for layout.
- Numbers and file sizes are converted to Persian digits for display only; the
  underlying values stay numeric.
- Mixed numeric / technical strings (memory ranges, byte counts, version ids)
  carry the `.num` helper (`direction: ltr; unicode-bidi: isolate`). Without it
  the bidi algorithm reorders `512–4096 MB` into `4096–512 MB`.
- Scroll containers use `display: flex; flex-direction: column`. Every direct
  child needs `flex: 0 0 auto` (`app.css` does this for `.content > *`),
  otherwise cards are shrunk to the viewport height and clipped.
- Latin technical identifiers (version ids, file names, Java paths) keep the
  monospace stack and LTR direction — wrap them in `dir="ltr"` when they mix
  with Persian text.
- Persian line-height is `1.75` instead of `1.55`.
- Letter spacing is reset to `0` for Persian display type; the Latin tracking
  rules would break Arabic-script joining.

---

## 9. Voice

- Short, factual, never cute. "Downloading assets", not "Hang tight, downloading cool stuff!".
- Always report what actually happened: file counts, checksum results, the exact
  Java version that was found.
- Errors say what failed and what to do next.
- English is the source of truth; Persian is a first-class translation, not a
  fallback.
