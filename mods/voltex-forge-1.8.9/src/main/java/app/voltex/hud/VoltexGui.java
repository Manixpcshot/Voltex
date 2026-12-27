package app.voltex.hud;

import net.minecraft.client.gui.GuiScreen;
import org.lwjgl.input.Keyboard;
import org.lwjgl.input.Mouse;

import java.io.IOException;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

/**
 * The Voltex menu. A glass window with a brand sidebar, section navigation and a
 * content area of cards, sliders and switches. Opened with Right Shift in game,
 * from the Voltex Menu button on the title screen, or from the pause menu.
 */
public final class VoltexGui extends GuiScreen {
    private static final String[] TABS = {"Modules", "Layout", "Appearance", "Performance", "Presets"};
    private static final String[] TAB_HINTS = {
            "Show, hide and bind every HUD module.",
            "Move, resize and snap elements with the mouse.",
            "Colours, glass and sizing of the whole HUD.",
            "Graphics quality, motion and the FPS counter.",
            "Save the whole setup to a slot and load it later.",
    };
    private static final int PANEL_W = 640;
    private static final int PANEL_H = 360;
    private static final int SIDE_W = 152;
    private static final int PAD = 16;
    private static final int HEAD_H = 52;
    private static final int FOOT_H = 26;
    private static final int NAV_Y = 96;
    private static final int NAV_H = 28;
    private static final int NAV_GAP = 4;
    private static final int CARD_H = 42;
    private static final int CARD_GAP = 6;
    private static final int ROW = 24;
    private static final int SLIDER_ROW = 32;
    private static final int CHIP_W = 60;
    private static final int SEARCH_W = 160;

    private final GuiScreen parent;
    private final List<Hit> hits = new ArrayList<Hit>();
    private Hit dragging;
    private int tab;
    private int mouseX;
    private int mouseY;
    /** Target scroll offset of the module grid in pixels. Drawing eases toward it. */
    private int scrollTarget;
    /** True when the module grid is longer than the window and can scroll. */
    private boolean scrollable;
    /** Visible vertical band of the module grid; clicks outside it are ignored. */
    private int bodyTop;
    private int bodyBottom;
    /** Module search text, typed while the search box has focus. */
    private String search = "";
    private boolean searchFocused;
    /** Element whose shortcut is being bound, or -1. */
    private int listening = -1;
    /** Status line for the presets tab. */
    private String presetNote = "";

    interface Slider {
        void set(float fraction);
    }

    private static final class Hit {
        final int x;
        final int y;
        final int w;
        final int h;
        final Runnable press;
        final Slider slider;
        /** True for hits inside the scrolling grid: they only count inside the visible band. */
        boolean clipped;

        Hit(int x, int y, int w, int h, Runnable press, Slider slider) {
            this.x = x;
            this.y = y;
            this.w = w;
            this.h = h;
            this.press = press;
            this.slider = slider;
        }

        boolean contains(int mx, int my) {
            return mx >= x && mx < x + w && my >= y && my < y + h;
        }
    }

    /** @param parent the screen to return to on close; null closes to the game. */
    public VoltexGui(GuiScreen parent) {
        this.parent = parent;
        // Start closed so the window slides and fades in.
        Ui.restart("menu.open");
    }

    @Override
    public boolean doesGuiPauseGame() {
        return false;
    }

    @Override
    public void drawScreen(int mx, int my, float partialTicks) {
        this.mouseX = mx;
        this.mouseY = my;
        Ui.beginFrame();
        HudConfig cfg = HudConfig.get();
        int accent = Theme.accent();
        float open = Ui.reveal("menu.open", 280);
        hits.clear();

        int pw = Math.min(PANEL_W, width - 20);
        int ph = Math.min(PANEL_H, height - 20);
        int px = (width - pw) / 2;
        int py = (height - ph) / 2 + Math.round((1f - open) * 14f);

        Ui.gradient(0, 0, width, height, Ui.fade(0x66000000, open), Ui.fade(0x99000000, open));
        Ui.halo(px, py, pw, ph, accent, open);
        Ui.glass(px, py, pw, ph, Theme.panel(), 0.94f, open);
        Ui.hgradient(px, py, pw, 2, Ui.fade(accent, open), Ui.fade(Theme.secondary(), open));

        drawSidebar(px, py, ph, cfg, open);

        int cx = px + SIDE_W + PAD;
        int cw = pw - SIDE_W - PAD * 2;
        drawHeader(cx, py, cw, open);

        int bodyY = py + HEAD_H;
        int availH = ph - HEAD_H - FOOT_H - 4;
        switch (tab) {
            case 0:
                drawModules(cx, bodyY, cw, availH, cfg, open);
                break;
            case 1:
                drawLayout(cx, bodyY, cw, open);
                break;
            case 2:
                drawAppearance(cx, bodyY, cw, cfg, open);
                break;
            case 3:
                drawPerformance(cx, bodyY, cw, cfg, open);
                break;
            default:
                drawPresets(cx, bodyY, cw, open);
                break;
        }

        // Footer: a divider, then the key hint on the left and the version on the right.
        int fy = py + ph - FOOT_H;
        Ui.rect(cx, fy, cw, 1, Ui.fade(0x22FFFFFF, open));
        String footer = listening >= 0
                ? "Press a key to bind · Esc cancels · Backspace clears"
                : scrollable && tab == 0
                        ? "Mouse wheel scrolls · Right Shift closes · saves automatically"
                        : "Right Shift closes · changes save automatically";
        Ui.text(fontRendererObj, footer, cx, fy + 9, Ui.fade(Theme.muted(), open), false);
    }

    /** Brand block and section list on the left. */
    private void drawSidebar(int px, int py, int ph, HudConfig cfg, float open) {
        int accent = Theme.accent();
        Ui.rect(px, py, SIDE_W, ph, Ui.fade(0x33000000, open));
        Ui.rect(px + SIDE_W, py + 14, 1, ph - 28, Ui.fade(0x1AFFFFFF, open));

        Ui.brandMark(px + PAD, py + 16, 26, accent, open);
        Ui.gradientText(fontRendererObj, "VOLTEX", px + PAD + 34, py + 15,
                Ui.fade(Theme.text(), open), Ui.fade(Theme.secondary(), open), 1.1f);
        Ui.text(fontRendererObj, "HUD suite v" + VoltexHudMod.VERSION, px + PAD + 34, py + 28,
                Ui.fade(Theme.muted(), open), false);

        // One indicator slides between the sections, so the selection feels connected.
        float indicatorY = Ui.animate("nav.y", NAV_Y + tab * (NAV_H + NAV_GAP));
        Ui.gradient(px + 8, Math.round(py + indicatorY), 3, NAV_H, Ui.fade(Theme.secondary(), open), Ui.fade(accent, open));
        for (int i = 0; i < TABS.length; i++) {
            int ny = py + NAV_Y + i * (NAV_H + NAV_GAP);
            int nx = px + 8;
            int nw = SIDE_W - 16;
            float hv = Ui.animate("hover.nav" + i, hover(nx, ny, nw, NAV_H) ? 1f : 0f);
            boolean selected = i == tab;
            if (selected) {
                Ui.surface(nx + 4, ny, nw - 4, NAV_H, accent, 0.18f, open);
            } else if (hv > 0f) {
                Ui.rect(nx + 4, ny, nw - 4, NAV_H, Ui.fade(0x14FFFFFF, hv * open));
            }
            Ui.text(fontRendererObj, TABS[i], nx + 14, ny + (NAV_H - 8) / 2,
                    Ui.fade(selected ? Theme.text() : Ui.mix(Theme.muted(), Theme.text(), hv), open), false);
            final int index = i;
            hits.add(new Hit(nx, ny, nw, NAV_H, () -> selectTab(index), null));
        }
    }

    /** Section title, its hint, and the module search box on the module tab. */
    private void drawHeader(int cx, int py, int cw, float open) {
        Ui.title(fontRendererObj, TABS[tab], cx, py + 14, Ui.fade(Theme.text(), open), 1.25f);
        Ui.text(fontRendererObj, TAB_HINTS[tab], cx, py + 33, Ui.fade(Theme.muted(), open), false);
        if (tab != 0) {
            return;
        }
        int sx = cx + cw - SEARCH_W;
        int sy = py + 14;
        float hv = Ui.animate("hover.search", hover(sx, sy, SEARCH_W, 22) ? 1f : 0f);
        Ui.surface(sx, sy, SEARCH_W, 22, Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.05f + 0.04f * hv), 0.95f, open);
        if (searchFocused) {
            Ui.outline(sx, sy, SEARCH_W, 22, Ui.fade(Theme.accent(), open));
        }
        boolean blink = (System.currentTimeMillis() / 500) % 2 == 0;
        boolean empty = search.isEmpty() && !searchFocused;
        String shown = empty ? "Search modules" : search + (searchFocused && blink ? "_" : "");
        Ui.text(fontRendererObj, shown, sx + 7, sy + 7,
                Ui.fade(empty ? Theme.muted() : Theme.text(), open), false);
        hits.add(new Hit(sx, sy, SEARCH_W, 22, () -> {
            searchFocused = true;
            listening = -1;
        }, null));
    }

    private void selectTab(int index) {
        tab = index;
        listening = -1;
        searchFocused = false;
    }

    /** Module cards in two columns, scrolled by pixel with easing, clipped to the body. */
    private void drawModules(int x, int y, int w, int availH, HudConfig cfg, float open) {
        String needle = search.toLowerCase(Locale.ROOT).trim();
        HudElement[] all = HudElement.values();
        List<Integer> shown = new ArrayList<Integer>();
        for (int i = 0; i < all.length; i++) {
            if (needle.isEmpty() || all[i].label().toLowerCase(Locale.ROOT).contains(needle)) {
                shown.add(i);
            }
        }
        scrollable = false;
        if (shown.isEmpty()) {
            Ui.text(fontRendererObj, "No module matches \"" + search + "\"", x, y + 4,
                    Ui.fade(Theme.muted(), open), false);
            return;
        }
        int colW = (w - CARD_GAP) / 2;
        int rowH = CARD_H + CARD_GAP;
        int rows = (shown.size() + 1) / 2;
        int contentH = rows * rowH - CARD_GAP;
        int maxScroll = Math.max(0, contentH - availH);
        scrollTarget = Math.max(0, Math.min(scrollTarget, maxScroll));
        scrollable = maxScroll > 0;
        // Ease toward the target so the wheel moves the grid smoothly.
        float offset = Ui.animate("scroll.modules", scrollTarget);
        bodyTop = y;
        bodyBottom = y + availH;
        Ui.clipBegin(x - 2, y, w + 4, availH);
        for (int r = 0; r < rows; r++) {
            int cy = y + r * rowH - Math.round(offset);
            if (cy + CARD_H <= y || cy >= y + availH) {
                continue;
            }
            for (int c = 0; c < 2; c++) {
                int slot = r * 2 + c;
                if (slot >= shown.size()) {
                    break;
                }
                moduleCard(x + c * (colW + CARD_GAP), cy, colW, shown.get(slot), cfg, open);
            }
        }
        Ui.clipEnd();
        if (scrollable) {
            Ui.scrollbar(x + w - 3, y, availH, availH, contentH, offset, Theme.accent(), open);
        }
    }

    /** One module: name, description, shortcut chip and switch. The whole card toggles. */
    private void moduleCard(int x, int y, int w, int idx, HudConfig cfg, float open) {
        HudElement element = HudElement.values()[idx];
        boolean on = cfg.visible[idx];
        float hv = Ui.animate("card." + idx, hover(x, y, w, CARD_H) ? 1f : 0f);
        float onV = Ui.animate("cardon." + idx, on ? 1f : 0f);
        int tint = Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.03f + 0.05f * hv);
        Ui.surface(x, y, w, CARD_H, tint, 0.92f, open);
        Ui.gradient(x, y + 8, 3, CARD_H - 16, Ui.fade(Ui.mix(Theme.muted(), Theme.secondary(), onV), open),
                Ui.fade(Ui.mix(Theme.muted(), Theme.accent(), onV), open));
        Ui.text(fontRendererObj, element.label(), x + 12, y + 7, Ui.fade(Theme.text(), open), false);
        Ui.text(fontRendererObj, element.description(), x + 12, y + 23, Ui.fade(Theme.muted(), open), false);

        int switchX = x + w - 38;
        int chipX = switchX - 8 - CHIP_W;
        int chipY = y + 13;
        boolean binding = listening == idx;
        String label = binding ? "press a key" : keyName(cfg.keys[idx]);
        int chipFill = binding ? Theme.accent() : Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.12f);
        Ui.rect(chipX, chipY, CHIP_W, 16, Ui.fade(chipFill, open));
        Ui.textCentered(fontRendererObj, label, chipX + CHIP_W / 2, chipY + 4,
                Ui.fade(binding ? Theme.panel() : Theme.text(), open), false);
        Ui.toggle(switchX, y + 15, onV, Ui.fade(Theme.accent(), open), Ui.fade(Theme.muted(), open),
                Ui.fade(0xFFFFFFFF, open));

        // Added in this order so the chip wins over the card underneath it.
        Hit card = new Hit(x, y, w, CARD_H, () -> set(() -> cfg.visible[idx] = !cfg.visible[idx]), null);
        Hit chip = new Hit(chipX, chipY, CHIP_W, 16, () -> listening = binding ? -1 : idx, null);
        card.clipped = true;
        chip.clipped = true;
        hits.add(card);
        hits.add(chip);
    }

    private void drawLayout(int x, int y, int w, float open) {
        button(x, y + 8, w, 30, "Open layout editor", "layout.edit", open, true, () ->
                mc.displayGuiScreen(new HudEditorGui(this)));
        button(x, y + 46, w, 30, "Reset positions and sizes", "layout.reset", open, false, () ->
                set(() -> HudConfig.get().resetLayout()));
        Ui.text(fontRendererObj, "The HUD stays visible behind this window while you change settings.",
                x, y + 92, Ui.fade(Theme.muted(), open), false);
    }

    private void drawAppearance(int x, int y, int w, HudConfig cfg, float open) {
        Ui.text(fontRendererObj, "Theme", x, y, Ui.fade(Theme.text(), open), false);
        int chipW = (w - 8) / 3;
        int chipH = 24;
        for (int i = 0; i < Theme.NAMES.length; i++) {
            int chx = x + (i % 3) * (chipW + 4);
            int chy = y + 16 + (i / 3) * (chipH + 6);
            final int index = i;
            boolean selected = cfg.theme == i;
            float hv = Ui.animate("hover.theme" + i, hover(chx, chy, chipW, chipH) ? 1f : 0f);
            Ui.surface(chx, chy, chipW, chipH, Ui.mix(Theme.panelOf(i), 0xFFFFFFFF, 0.05f * hv), 0.95f, open);
            Ui.rect(chx + 3, chy + chipH - 4, chipW - 6, 2, Ui.fade(Theme.accentOf(i), open));
            if (selected) {
                Ui.outline(chx, chy, chipW, chipH, Ui.fade(Theme.accent(), open));
            }
            Ui.textCentered(fontRendererObj, Theme.NAMES[i], chx + chipW / 2, chy + 8,
                    Ui.fade(0xFFFFFFFF, open), false);
            hits.add(new Hit(chx, chy, chipW, chipH, () -> set(() -> cfg.theme = index), null));
        }
        int sy = y + 80;
        sliderRow(x, sy, w, "opacity", "Glass opacity", cfg.opacity + "%",
                fraction(cfg.opacity, HudConfig.OPACITY_MIN, HudConfig.OPACITY_MAX),
                f -> set(() -> cfg.opacity = Math.round(lerp(HudConfig.OPACITY_MIN, HudConfig.OPACITY_MAX, f))), open);
        sliderRow(x, sy + SLIDER_ROW, w, "scale", "HUD scale", cfg.scale + "%",
                fraction(cfg.scale, HudConfig.SCALE_MIN, HudConfig.SCALE_MAX),
                f -> set(() -> cfg.scale = Math.round(lerp(HudConfig.SCALE_MIN, HudConfig.SCALE_MAX, f))), open);
        int ty = sy + 2 * SLIDER_ROW + 6;
        toggleRow(x, ty, w, "bg", "Glass background", cfg.background,
                () -> set(() -> cfg.background = !cfg.background), open);
        toggleRow(x, ty + ROW, w, "shadow", "Text shadow", cfg.shadow,
                () -> set(() -> cfg.shadow = !cfg.shadow), open);
        toggleRow(x, ty + ROW * 2, w, "menus", "Voltex title and pause menus", cfg.customMenus,
                () -> set(() -> cfg.customMenus = !cfg.customMenus), open);
    }

    /** Graphics and motion. Lower quality and solid panels cost fewer draw calls. */
    private void drawPerformance(int x, int y, int w, HudConfig cfg, float open) {
        String[] qualityNames = {"Low", "Balanced", "High"};
        Ui.text(fontRendererObj, "Graphics quality", x, y, Ui.fade(Theme.text(), open), false);
        int qw = (w - 8) / 3;
        for (int i = 0; i < qualityNames.length; i++) {
            int qx = x + i * (qw + 4);
            boolean selected = cfg.quality == i;
            final int index = i;
            float hv = Ui.animate("hover.quality" + i, hover(qx, y + 14, qw, 22) ? 1f : 0f);
            Ui.surface(qx, y + 14, qw, 22, Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.06f + 0.08f * hv),
                    selected ? 1f : 0.7f, open);
            if (selected) {
                Ui.outline(qx, y + 14, qw, 22, Ui.fade(Theme.accent(), open));
            }
            Ui.textCentered(fontRendererObj, qualityNames[i], qx + qw / 2, y + 21,
                    Ui.fade(selected ? Theme.text() : Theme.muted(), open), false);
            hits.add(new Hit(qx, y + 14, qw, 22, () -> set(() -> cfg.quality = index), null));
        }
        int ry = y + 44;
        toggleRow(x, ry, w, "solid", "Solid panels (no glass)", cfg.solid,
                () -> set(() -> cfg.solid = !cfg.solid), open);
        toggleRow(x, ry + ROW, w, "anim", "Animations", cfg.animations,
                () -> set(() -> cfg.animations = !cfg.animations), open);
        sliderRow(x, ry + ROW * 2 + 10, w, "speed", "Animation speed", String.valueOf(cfg.animSpeed),
                fraction(cfg.animSpeed, HudConfig.SPEED_MIN, HudConfig.SPEED_MAX),
                f -> set(() -> cfg.animSpeed = Math.round(lerp(HudConfig.SPEED_MIN, HudConfig.SPEED_MAX, f))), open);
        int fy = ry + ROW * 2 + 50;
        toggleRow(x, fy, w, "fpslabel", "FPS counter shows the word FPS", cfg.fpsLabel,
                () -> set(() -> cfg.fpsLabel = !cfg.fpsLabel), open);
        toggleRow(x, fy + ROW, w, "fpscolor", "Colour FPS by value", cfg.fpsColor,
                () -> set(() -> cfg.fpsColor = !cfg.fpsColor), open);
    }

    /** Three save slots. Each keeps the whole HUD setup: layout, sizes, modules, shortcuts and look. */
    private void drawPresets(int x, int y, int w, float open) {
        for (int slot = 1; slot <= HudConfig.PRESET_SLOTS; slot++) {
            int ry = y + (slot - 1) * 40;
            Ui.surface(x, ry, w, 32, Theme.panel(), 0.85f, open);
            boolean saved = HudConfig.slotFile(slot).isFile();
            Ui.text(fontRendererObj, "Slot " + slot, x + 10, ry + 12, Ui.fade(Theme.text(), open), false);
            Ui.text(fontRendererObj, saved ? "saved" : "empty", x + 70, ry + 12,
                    Ui.fade(saved ? Theme.accent() : Theme.muted(), open), false);
            final int index = slot;
            button(x + w - 160, ry + 6, 72, 20, "Save", "preset.save" + slot, open, false, () -> savePreset(index));
            button(x + w - 82, ry + 6, 72, 20, "Load", "preset.load" + slot, open, false, () -> loadPreset(index));
        }
        if (!presetNote.isEmpty()) {
            Ui.text(fontRendererObj, presetNote, x, y + HudConfig.PRESET_SLOTS * 40 + 6,
                    Ui.fade(Theme.accent(), open), false);
        }
    }

    private void savePreset(int slot) {
        HudConfig.get().saveTo(HudConfig.slotFile(slot));
        presetNote = "Saved to slot " + slot + ".";
    }

    private void loadPreset(int slot) {
        HudConfig cfg = HudConfig.get();
        if (cfg.loadFrom(HudConfig.slotFile(slot))) {
            cfg.save();
            presetNote = "Loaded slot " + slot + ".";
        } else {
            presetNote = "Slot " + slot + " is empty.";
        }
    }

    /** Runs a change to the config, then saves it right away. */
    private static void set(Runnable change) {
        change.run();
        HudConfig.get().save();
    }

    private void toggleRow(int x, int y, int w, String id, String label, boolean on, Runnable toggle, float open) {
        float hv = Ui.animate("hover." + id, hover(x, y, w, ROW - 2) ? 1f : 0f);
        Ui.rect(x, y, w, ROW - 2, Ui.fade(0x14FFFFFF, hv * open));
        Ui.text(fontRendererObj, label, x + 6, y + 6, Ui.fade(Theme.text(), open), false);
        float onV = Ui.animate("toggle." + id, on ? 1f : 0f);
        Ui.toggle(x + w - 32, y + 4, onV, Ui.fade(Theme.accent(), open), Ui.fade(Theme.muted(), open),
                Ui.fade(0xFFFFFFFF, open));
        hits.add(new Hit(x, y, w, ROW - 2, toggle, null));
    }

    private void sliderRow(int x, int y, int w, String id, String label, String value, float fraction,
                           Slider slider, float open) {
        Ui.text(fontRendererObj, label, x + 4, y, Ui.fade(Theme.text(), open), false);
        Ui.text(fontRendererObj, value, x + w - fontRendererObj.getStringWidth(value) - 4, y,
                Ui.fade(Theme.muted(), open), false);
        float shown = Ui.animate("slider." + id, Math.max(0f, Math.min(1f, fraction)));
        int barY = y + 16;
        Ui.rect(x, barY, w, 4, Ui.fade(Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.22f), open));
        Ui.hgradient(x, barY, Math.round(w * shown), 4, Ui.fade(Theme.accent(), open), Ui.fade(Theme.secondary(), open));
        Ui.rect(x + Math.round(w * shown) - 4, barY - 4, 8, 12, Ui.fade(0xFFFFFFFF, open));
        hits.add(new Hit(x, barY - 6, w, 16, null, slider));
    }

    private void button(int x, int y, int w, int h, String label, String id, float open, boolean primary,
                        Runnable press) {
        float hv = Ui.animate("hover." + id, hover(x, y, w, h) ? 1f : 0f);
        int tint = primary
                ? Ui.mix(Theme.accent(), 0xFFFFFFFF, 0.1f * hv)
                : Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.08f + 0.1f * hv);
        if (primary) {
            Ui.hgradient(x, y, w, h, Ui.fade(Ui.mix(Theme.accent(), 0xFFFFFFFF, 0.1f * hv), open),
                    Ui.fade(Ui.mix(Theme.secondary(), 0xFFFFFFFF, 0.1f * hv), open));
        } else {
            Ui.surface(x, y, w, h, tint, 0.95f, open);
        }
        Ui.textCentered(fontRendererObj, label, x + w / 2, y + (h - 8) / 2,
                Ui.fade(primary ? Theme.panel() : Theme.text(), open), false);
        hits.add(new Hit(x, y, w, h, press, null));
    }

    private static float fraction(int value, int min, int max) {
        return (value - min) / (float) (max - min);
    }

    private static float lerp(int min, int max, float f) {
        return min + Math.max(0f, Math.min(1f, f)) * (max - min);
    }

    private static String keyName(int code) {
        if (code == 0) {
            return "no key";
        }
        String name = Keyboard.getKeyName(code);
        return name == null || name.isEmpty() ? "key " + code : name;
    }

    private boolean hover(int x, int y, int w, int h) {
        return mouseX >= x && mouseX < x + w && mouseY >= y && mouseY < y + h;
    }

    @Override
    protected void mouseClicked(int mx, int my, int button) throws IOException {
        if (button != 0) {
            return;
        }
        for (int i = hits.size() - 1; i >= 0; i--) {
            Hit hit = hits.get(i);
            if (!hit.contains(mx, my)) {
                continue;
            }
            if (hit.clipped && (my < bodyTop || my >= bodyBottom)) {
                continue;
            }
            if (hit.slider != null) {
                dragging = hit;
                applySlider(hit, mx);
            } else if (hit.press != null) {
                hit.press.run();
            }
            return;
        }
        // Clicking empty space leaves the search box and cancels a pending bind.
        searchFocused = false;
        listening = -1;
    }

    @Override
    public void handleMouseInput() throws IOException {
        super.handleMouseInput();
        int wheel = Mouse.getEventDWheel();
        if (wheel != 0 && tab == 0) {
            scrollTarget -= Integer.signum(wheel) * 36;
        }
    }

    @Override
    protected void mouseClickMove(int mx, int my, int button, long timeSinceLastClick) {
        if (dragging != null) {
            applySlider(dragging, mx);
        }
    }

    @Override
    protected void mouseReleased(int mx, int my, int state) {
        if (dragging != null) {
            dragging = null;
            HudConfig.get().save();
        }
    }

    private static void applySlider(Hit hit, int mx) {
        float f = (mx - hit.x) / (float) Math.max(1, hit.w);
        hit.slider.set(Math.max(0f, Math.min(1f, f)));
    }

    @Override
    protected void keyTyped(char typedChar, int keyCode) throws IOException {
        HudConfig cfg = HudConfig.get();
        if (listening >= 0) {
            if (keyCode != Keyboard.KEY_ESCAPE) {
                boolean clear = keyCode == Keyboard.KEY_BACK || keyCode == Keyboard.KEY_DELETE;
                int bound = clear ? 0 : keyCode;
                int idx = listening;
                set(() -> cfg.keys[idx] = bound);
            }
            listening = -1;
            return;
        }
        if (searchFocused) {
            if (keyCode == Keyboard.KEY_ESCAPE || keyCode == Keyboard.KEY_RETURN) {
                searchFocused = false;
            } else if (keyCode == Keyboard.KEY_BACK) {
                if (!search.isEmpty()) {
                    search = search.substring(0, search.length() - 1);
                }
            } else if (typedChar >= 32 && typedChar != 127 && search.length() < 24) {
                search += typedChar;
            }
            return;
        }
        if (keyCode == Keyboard.KEY_ESCAPE || keyCode == Keyboard.KEY_RSHIFT
                || keyCode == VoltexHudMod.openKeyCode()) {
            mc.displayGuiScreen(parent);
        }
    }

    @Override
    public void onGuiClosed() {
        HudConfig.get().save();
    }
}
