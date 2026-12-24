# Voltex Launcher

A fast, modern Minecraft launcher for Windows and Linux, built with **Tauri 2**
(Rust backend, WebView2/WebKit rendering) and **React + TypeScript**.

> ## Important notice
> **Voltex Launcher is an unofficial project.** It is **not affiliated with,
> endorsed by or connected to Mojang Studios or Microsoft.** "Minecraft" is a
> trademark of Mojang Synergies AB. All game files are downloaded at runtime
> from Mojang's official public servers; nothing proprietary is redistributed
> with this project. You still need to own Minecraft to play it.
>
> No official Mojang or Microsoft artwork, logo or screenshot is used here. The
> Voltex mark is an original SVG drawn for this project.

---

## Status — Phase 1

This release contains the complete install pipeline. Launching the game is
phase 2.

| Feature | State |
|---|---|
| Official Mojang version manifest (`version_manifest_v2.json`) | ✅ |
| Download client jar, libraries, natives and asset objects | ✅ |
| SHA-1 verification of every downloaded file (with retry + `.part` files) | ✅ |
| Live progress + log stream from Rust to the UI via Tauri events | ✅ |
| Java detection per machine with per-version compatibility check | ✅ |
| RAM allocation settings, clamped to real hardware | ✅ |
| Launching the game, accounts, skins, mod loaders, Java auto-download | ⏳ phase 2 |

---

## Downloads

Latest build: **[github.com/Manixpcshot/Voltex/releases/latest](https://github.com/Manixpcshot/Voltex/releases/latest)**

Every tagged build publishes a GitHub release with:

| Platform | Artifact |
|---|---|
| Windows | `Voltex Launcher_<version>_x64-setup.exe` (NSIS installer) |
| Windows | `Voltex Launcher_<version>_x64_en-US.msi` (MSI installer) |
| Windows | `VoltexLauncher_<version>_windows_portable.zip` (extract & run) |
| Linux | `voltex-launcher_<version>_amd64.deb` |
| Linux | `voltex-launcher_<version>_amd64.AppImage` |

The Windows build needs the **Microsoft Edge WebView2 Runtime** (already present
on Windows 11 and current Windows 10; the installer can bootstrap it).

---

## How it works

The interface is deliberately dumb: **all Minecraft logic lives in Rust**, the
React layer only renders what the backend returns and listens to events.

```
┌───────────────────────────── React (WebView) ─────────────────────────────┐
│  views / i18n / styles        src/api.ts  ── invoke() ──►  commands        │
│                               ▲                                           │
│                               └── listen("voltex://progress", …)           │
└───────────────────────────────────┬───────────────────────────────────────┘
                                    │ Tauri IPC
┌───────────────────────────────────▼───────────────────────────────────────┐
│  Rust core (src-tauri/src)                                                │
│                                                                           │
│  commands.rs   thin IPC wrappers, state, install lock, cancel flag         │
│  minecraft/                                                               │
│    manifest.rs  official version manifest, CDN base URLs                   │
│    version.rs   version json model + Mojang rule engine + Java mapping     │
│    assets.rs    asset index model and object paths                         │
│    installer.rs 6-stage pipeline: manifest → version → client →            │
│                 libraries (+natives) → asset index → objects               │
│  net.rs        HTTP client, streaming downloads, SHA-1 verification,       │
│                bounded-concurrency batches, retries                       │
│  java.rs       JVM discovery (JAVA_HOME, PATH, vendor dirs, Minecraft       │
│                runtime, custom path) + `java -version` parsing            │
│  settings.rs   persisted settings (language, RAM, Java path, game dir …)   │
│  system.rs     total memory / cores for bounding the RAM slider           │
│  events.rs     throttled progress + log events                            │
└───────────────────────────────────────────────────────────────────────────┘
```

### Download safety

- Every file is written to `<name>.part`, hashed **while streaming**, then
  renamed into place only if the SHA-1 from the version manifest matches.
- A mismatch deletes the partial file and retries (3 attempts, exponential
  backoff). Corrupted files are never visible to the game.
- Existing files are skipped when their checksum still matches, so a second run
  is a verification pass, not a re-download.
- Asset objects are deduplicated by hash and fetched with a bounded number of
  parallel connections (configurable, 1–32, default 12).

### Java detection

Candidates are collected from, in order:

1. the custom path from the settings,
2. `JAVA_HOME` / `JDK_HOME`,
3. every `PATH` entry,
4. vendor directories (Temurin, Oracle, Microsoft, Corretto, Zulu, BellSoft,
   Semeru, SapMachine, JetBrains, GraalVM, …),
5. Minecraft's own runtime folders, including the Microsoft Store launcher.

Each candidate is executed with `java -version`, its major version and vendor are
parsed (`1.8.0_392` → 8, `17.0.8` → 17), and it is compared against the
requirement of the selected game version (`javaVersion.majorVersion` from the
version json, with a release-date fallback for old versions).

### Data locations

| What | Windows | Linux |
|---|---|---|
| Settings | `%APPDATA%\Voltex\settings.json` | `~/.config/Voltex/settings.json` |
| Versions / libraries / assets | `%APPDATA%\Voltex\minecraft` | `~/.local/share/Voltex/minecraft` |

Layout inside the game directory is the standard Mojang one (`versions/<id>/`,
`libraries/`, `assets/indexes/`, `assets/objects/xx/…`, `natives/<id>/`), so the
folder is interchangeable with the official launcher.

---

## Brand

The full visual language (colours, type, logo construction, motion, RTL rules)
lives in **[BRAND.md](BRAND.md)**. Quick reference:

| Token | Value |
|---|---|
| Background | `#0D0F1A` |
| Surface | `#161A2B` |
| Primary | `#7C3AED` |
| Accent | `#22D3EE` |
| Text | `#F1F5F9` |
| Muted | `#94A3B8` |

Fonts: **Space Grotesk**, **Inter**, **Vazirmatn** — bundled as woff2 files
inside the app, no runtime font requests.

---

## Languages

English is the primary language, Persian (فارسی) is the second one and switches
the entire interface to RTL. Both dictionaries are typed, so a missing
translation is a compile error.

```
src/i18n.ts          dictionaries (en, fa) + translate()
src/language.tsx     LanguageProvider / useI18n hook
```

The language choice is stored in `settings.json` and applied on the next start.

---

## Development

Requirements: Node 20+, Rust 1.77+, and the Tauri system dependencies for your
platform ([docs](https://tauri.app/start/prerequisites/)).

```bash
npm install
npm run tauri dev      # desktop app with hot reload
npm run typecheck      # TypeScript
cd src-tauri && cargo check
```

### Front-end only preview

```bash
npm run dev            # http://localhost:1420
```

Opened in a plain browser there is no Rust backend, so `src/demo.ts` answers the
same commands with fake data (including a simulated install) to review the design.
The packaged app never uses it.

### Tests

```bash
cd src-tauri && cargo test --lib     # rule engine, maven paths, Java parsing
```

### Building installers

```bash
npx tauri build --bundles nsis,msi          # Windows
npx tauri build --bundles deb,appimage      # Linux
```

CI (`.github/workflows/ci.yml`) runs typecheck, `vite build`, `cargo check` and
`cargo test` on Ubuntu and Windows. Pushing a `v*` tag runs
`.github/workflows/release.yml`, which builds the Windows setup/MSI/portable zip
and the Linux deb/AppImage, then publishes them as a GitHub release.

### Releasing

```bash
git tag v0.1.1
git push origin v0.1.1
```

The tag starts `.github/workflows/release.yml`, which builds the Windows setup,
MSI and portable zip plus the Linux deb and AppImage, and publishes them as a
GitHub release. A manual `workflow_dispatch` runs the same builds without
publishing, so a broken bundle is caught before a tag is cut.

### Regenerating icons

```bash
npm run icons                                        # redraws the SVG sources
npx tauri icon tmp/app-icon.png -o src-tauri/icons    # rebuilds png/ico/icns
```

---

## Project structure

```
.
├── BRAND.md                 brand + interface guide
├── src/                     React + TypeScript UI
│   ├── api.ts               typed IPC bridge
│   ├── demo.ts              browser-only design preview backend
│   ├── i18n.ts              English + Persian dictionaries
│   ├── components/          Sidebar, HomeView, VersionsView, SettingsView, …
│   ├── assets/brand/        logo SVGs
│   └── styles/              theme tokens + components
├── src-tauri/               Rust core
│   ├── src/commands.rs      IPC surface
│   ├── src/minecraft/       manifest, version json, assets, installer
│   ├── src/net.rs           downloads + SHA-1 verification
│   ├── src/java.rs          JVM discovery
│   └── tauri.conf.json      window, bundle and CSP configuration
└── .github/workflows/       CI + release pipeline
```

---

## Roadmap

- **Phase 2** — launch the game (`-cp` classpath, natives path, JVM args from the
  RAM settings), account management, crash log viewer, Java runtime download.
- **Phase 3** — mod loaders (Fabric/Quilt/Forge/NeoForge), modpack import,
  profile isolation.

---

## License

MIT — see [LICENSE](LICENSE).

---

## خلاصه فارسی

**ولتکس لانچر** یک لانچر غیررسمی ماینکرفت برای ویندوز و لینوکس است که با
Tauri 2 (بک‌اند Rust) و React ساخته شده. این نسخه **مرحله اول** است:

- دریافت لیست نسخه‌ها از version manifest رسمی موجانگ
- دانلود نسخه انتخابی (client، libraries، assets) با بررسی SHA-1
- نمایش نوار پیشرفت زنده با event های Tauri
- تشخیص نسخه سازگار جاوا روی سیستم
- تنظیم مقدار RAM

انگلیسی زبان اصلی و فارسی زبان دوم است (رابط کاربری کامل راست‌به‌چپ می‌شود).
اجرای بازی در مرحله دوم اضافه خواهد شد.

> این پروژه **غیررسمی** است و هیچ وابستگی یا ارتباطی با موجانگ استودیوز یا
> مایکروسافت ندارد.
