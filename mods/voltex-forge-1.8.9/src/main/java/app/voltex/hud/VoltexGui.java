package app.voltex.hud;

import net.minecraft.client.gui.GuiScreen;
import org.lwjgl.input.Keyboard;
import org.lwjgl.input.Mouse;

import java.io.IOException;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

/**
 * The Voltex menu (Right Shift). Lunar-style header tabs with a search box, and
 * Badlion-style module cards with a toggle and a shortcut chip on each card.
 */
public final class VoltexGui extends GuiScreen {
    private static final String[] TABS = {"Modules", "Layout", "Appearance", "Motion", "Presets"};
    private static final int PANEL_W = 560;
    private static final int PANEL_H = 300;
    private static final int HEADER = 30;
    private static final int PAD = 10;
    private static final int CARD_H = 40;
    private static final int CARD_GAP = 6;
    private static final int ROW = 22;
    private static final int SLIDER_ROW = 30;
    private static final int CHIP_W = 54;
    private static final int SEARCH_MAX_W = 130;

    private final List<Hit> hits = new ArrayList<Hit>();
    /** First visible row of the module grid; the wheel moves it. */
    private int scrollRow;
    /** True when the module grid is longer than the panel and can scroll. */
    private boolean scrollable;
    private Hit dragging;
    private int tab;
    private int mouseX;
    private int mouseY;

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

    public VoltexGui() {
        // Start closed so the panel slides and fades in.
        Ui.set("menu.open", 0f);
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
        int panel = Theme.panel();
        float open = Ui.animate("menu.open", 1f);
        hits.clear();

        int pw = Math.min(PANEL_W, width - 20);
        int ph = Math.min(PANEL_H, height - 20);
        int px = (width - pw) / 2;
        int py = (height - ph) / 2 + Math.round((1f - open) * 14f);

        Ui.rect(0, 0, width, height, Ui.fade(0x66000000, open));
        Ui.rect(px, py, pw, ph, Ui.fade(panel, open));
        Ui.outline(px, py, pw, ph, Ui.fade(accent, open));

        drawHeader(px, py, pw, cfg, open);

        int cx = px + PAD;
        int cy = py + HEADER + PAD;
        int cw = pw - PAD * 2;
        switch (tab) {
            case 0:
                drawModules(cx, cy, cw, ph - HEADER - PAD * 2 - 18, cfg, open);
                break;
            case 1:
                drawLayout(cx, cy, cw, open);
                break;
            case 2:
                drawAppearance(cx, cy, cw, cfg, open);
                break;
            case 3:
                drawMotion(cx, cy, cw, cfg, open);
                break;
            default:
                drawPresets(cx, cy, cw, open);
                break;
        }

        String footer = listening >= 0
                ? "Press a key to bind · Esc cancels · Backspace clears"
                : scrollable && tab == 0
                        ? "Mouse wheel scrolls · Right Shift closes · changes save automatically"
                        : "Right Shift closes · changes save automatically";
        Ui.text(fontRendererObj, footer, cx, py + ph - 14, Ui.fade(Theme.muted(), open), false);
    }

    /** Logo, tabs and search box. */
    private void drawHeader(int px, int py, int pw, HudConfig cfg, float open) {
        int accent = Theme.accent();
        Ui.rect(px, py, pw, HEADER, Ui.fade(Ui.mix(Theme.panel(), 0xFF000000, 0.25f), open));
        Ui.rect(px + 10, py + 8, 14, 14, Ui.fade(accent, open));
        Ui.textCentered(fontRendererObj, "V", px + 17, py + 11, Ui.fade(Theme.panel(), open), false);
        Ui.text(fontRendererObj, "VOLTEX", px + 30, py + 11, Ui.fade(Theme.text(), open), cfg.shadow);

        int searchW = Math.min(SEARCH_MAX_W, pw / 4);
        int searchX = px + pw - searchW - 8;
        int tabX = px + 96;
        int tabW = Math.max(36, (searchX - tabX - 6) / TABS.length);
        for (int i = 0; i < TABS.length; i++) {
            int tx = tabX + i * tabW;
            boolean selected = i == tab;
            float hv = Ui.animate("hover.tab" + i, hover(tx, py + 6, tabW - 4, 18) ? 1f : 0f);
            Ui.rect(tx, py + 6, tabW - 4, 18, Ui.fade(selected ? accent : Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.06f + 0.08f * hv), open));
            Ui.textCentered(fontRendererObj, TABS[i], tx + (tabW - 4) / 2, py + 11,
                    Ui.fade(selected ? Theme.panel() : Theme.text(), open), false);
            final int index = i;
            hits.add(new Hit(tx, py + 6, tabW - 4, 18, () -> selectTab(index), null));
        }

        boolean focus = searchFocused;
        int sy = py + 6;
        Ui.rect(searchX, sy, searchW, 18, Ui.fade(Ui.mix(Theme.panel(), 0xFFFFFFFF, focus ? 0.14f : 0.06f), open));
        Ui.outline(searchX, sy, searchW, 18, Ui.fade(focus ? accent : Theme.muted(), open));
        boolean blink = (System.currentTimeMillis() / 500) % 2 == 0;
        String shown = search.isEmpty() && !focus
                ? "Search modules"
                : search + (focus && blink ? "_" : "");
        Ui.text(fontRendererObj, shown, searchX + 5, sy + 5,
                Ui.fade(search.isEmpty() && !focus ? Theme.muted() : Theme.text(), open), false);
        hits.add(new Hit(searchX, sy, searchW, 18, () -> {
            searchFocused = true;
            listening = -1;
        }, null));
    }

    private void selectTab(int index) {
        tab = index;
        listening = -1;
        searchFocused = false;
    }

    /** Module cards in two columns, scrolled by row so the grid fits the panel. */
    private void drawModules(int x, int y, int w, int availH, HudConfig cfg, float open) {
        String needle = search.toLowerCase(Locale.ROOT).trim();
        HudElement[] all = HudElement.values();
        List<Integer> shown = new ArrayList<Integer>();
        for (int i = 0; i < all.length; i++) {
            if (needle.isEmpty() || all[i].label().toLowerCase(Locale.ROOT).contains(needle)) {
                shown.add(i);
            }
        }
        if (shown.isEmpty()) {
            scrollable = false;
            Ui.text(fontRendererObj, "No module matches \"" + search + "\"", x, y + 4,
                    Ui.fade(Theme.muted(), open), false);
            return;
        }
        int colW = (w - CARD_GAP) / 2;
        int rowH = CARD_H + CARD_GAP;
        int rows = (shown.size() + 1) / 2;
        int visibleRows = Math.max(1, (availH + CARD_GAP) / rowH);
        scrollRow = Math.max(0, Math.min(scrollRow, rows - visibleRows));
        scrollable = rows > visibleRows;
        for (int r = scrollRow; r < Math.min(rows, scrollRow + visibleRows); r++) {
            for (int c = 0; c < 2; c++) {
                int slot = r * 2 + c;
                if (slot >= shown.size()) {
                    break;
                }
                moduleCard(x + c * (colW + CARD_GAP), y + (r - scrollRow) * rowH, colW,
                        shown.get(slot), cfg, open);
            }
        }
    }

    /** One module: name, description, shortcut chip, and an on/off switch. The whole card toggles. */
    private void moduleCard(int x, int y, int w, int idx, HudConfig cfg, float open) {
        boolean on = cfg.visible[idx];
        float hv = Ui.animate("card." + idx, hover(x, y, w, CARD_H) ? 1f : 0f);
        float onV = Ui.animate("cardon." + idx, on ? 1f : 0f);
        int fill = Ui.mix(Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.05f), Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.1f), hv);
        Ui.rect(x, y, w, CARD_H, Ui.fade(fill, open));
        Ui.rect(x, y, 3, CARD_H, Ui.fade(Ui.mix(Theme.muted(), Theme.accent(), onV), open));
        HudElement element = HudElement.values()[idx];
        Ui.text(fontRendererObj, element.label(), x + 10, y + 7, Ui.fade(Theme.text(), open), false);
        Ui.text(fontRendererObj, element.description(), x + 10, y + 22, Ui.fade(Theme.muted(), open), false);

        int switchX = x + w - 30 - 8;
        int chipX = switchX - 8 - CHIP_W;
        int chipY = y + 12;
        boolean binding = listening == idx;
        String label = binding ? "press key" : keyName(cfg.keys[idx]);
        int chipFill = binding ? Theme.accent() : Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.12f);
        Ui.rect(chipX, chipY, CHIP_W, 16, Ui.fade(chipFill, open));
        Ui.textCentered(fontRendererObj, label, chipX + CHIP_W / 2, chipY + 4,
                Ui.fade(binding ? Theme.panel() : Theme.text(), open), false);

        Ui.toggle(switchX, y + 14, onV, Ui.fade(Theme.accent(), open), Ui.fade(Theme.muted(), open),
                Ui.fade(0xFFFFFFFF, open));

        // Added in this order so the chip and switch win over the card underneath them.
        hits.add(new Hit(x, y, w, CARD_H, () -> set(() -> cfg.visible[idx] = !cfg.visible[idx]), null));
        hits.add(new Hit(chipX, chipY, CHIP_W, 16, () -> listening = binding ? -1 : idx, null));
    }

    private void drawLayout(int x, int y, int w, float open) {
        Ui.text(fontRendererObj, "Place the HUD anywhere on screen.", x, y, Ui.fade(Theme.muted(), open), false);
        button(x, y + 18, w, 22, "Open HUD editor", "layout.edit", open, () ->
                mc.displayGuiScreen(new HudEditorGui(this)));
        button(x, y + 48, w, 22, "Reset positions", "layout.reset", open, () ->
                set(() -> HudConfig.get().resetLayout()));
    }

    private void drawAppearance(int x, int y, int w, HudConfig cfg, float open) {
        Ui.text(fontRendererObj, "Theme", x, y, Ui.fade(Theme.text(), open), false);
        int chipW = (w - 8) / 3;
        int chipH = 18;
        for (int i = 0; i < Theme.NAMES.length; i++) {
            int chx = x + (i % 3) * (chipW + 4);
            int chy = y + 14 + (i / 3) * (chipH + 4);
            final int index = i;
            boolean selected = cfg.theme == i;
            float hv = Ui.animate("hover.theme" + i, hover(chx, chy, chipW, chipH) ? 1f : 0f);
            Ui.rect(chx, chy, chipW, chipH, Ui.fade(Ui.mix(Theme.panelOf(i), 0xFFFFFFFF, 0.06f * hv), open));
            Ui.rect(chx, chy + chipH - 2, chipW, 2, Ui.fade(Theme.accentOf(i), open));
            if (selected) {
                Ui.outline(chx, chy, chipW, chipH, Ui.fade(Theme.accent(), open));
            }
            Ui.textCentered(fontRendererObj, Theme.NAMES[i], chx + chipW / 2, chy + 5,
                    Ui.fade(0xFFFFFFFF, open), false);
            hits.add(new Hit(chx, chy, chipW, chipH, () -> set(() -> cfg.theme = index), null));
        }
        int sy = y + 14 + 2 * (18 + 4) + 8;
        sliderRow(x, sy, w, "opacity", "Opacity", cfg.opacity + "%",
                fraction(cfg.opacity, HudConfig.OPACITY_MIN, HudConfig.OPACITY_MAX),
                f -> cfg.opacity = Math.round(lerp(HudConfig.OPACITY_MIN, HudConfig.OPACITY_MAX, f)), open);
        sliderRow(x, sy + SLIDER_ROW, w, "scale", "HUD scale", cfg.scale + "%",
                fraction(cfg.scale, HudConfig.SCALE_MIN, HudConfig.SCALE_MAX),
                f -> cfg.scale = Math.round(lerp(HudConfig.SCALE_MIN, HudConfig.SCALE_MAX, f)), open);
        int ty = sy + 2 * SLIDER_ROW + 4;
        toggleRow(x, ty, w, "bg", "Background", cfg.background,
                () -> set(() -> cfg.background = !cfg.background), open);
        toggleRow(x, ty + ROW, w, "shadow", "Text shadow", cfg.shadow,
                () -> set(() -> cfg.shadow = !cfg.shadow), open);
    }

    private void drawMotion(int x, int y, int w, HudConfig cfg, float open) {
        toggleRow(x, y, w, "anim", "Animations", cfg.animations,
                () -> set(() -> cfg.animations = !cfg.animations), open);
        sliderRow(x, y + ROW + 8, w, "speed", "Animation speed", String.valueOf(cfg.animSpeed),
                fraction(cfg.animSpeed, HudConfig.SPEED_MIN, HudConfig.SPEED_MAX),
                f -> cfg.animSpeed = Math.round(lerp(HudConfig.SPEED_MIN, HudConfig.SPEED_MAX, f)), open);
    }

    /** Three save slots. Each keeps the whole HUD setup: layout, modules, shortcuts and look. */
    private void drawPresets(int x, int y, int w, float open) {
        Ui.text(fontRendererObj, "Save the whole setup to a slot, then load it any time.", x, y,
                Ui.fade(Theme.muted(), open), false);
        for (int slot = 1; slot <= HudConfig.PRESET_SLOTS; slot++) {
            int ry = y + 18 + (slot - 1) * 30;
            Ui.rect(x, ry, w, 26, Ui.fade(0x1AFFFFFF, open));
            boolean saved = HudConfig.slotFile(slot).isFile();
            Ui.text(fontRendererObj, "Slot " + slot, x + 6, ry + 9, Ui.fade(Theme.text(), open), false);
            Ui.text(fontRendererObj, saved ? "saved" : "empty", x + 64, ry + 9,
                    Ui.fade(saved ? Theme.accent() : Theme.muted(), open), false);
            final int index = slot;
            button(x + w - 150, ry + 3, 66, 20, "Save", "preset.save" + slot, open, () -> savePreset(index));
            button(x + w - 78, ry + 3, 72, 20, "Load", "preset.load" + slot, open, () -> loadPreset(index));
        }
        if (!presetNote.isEmpty()) {
            Ui.text(fontRendererObj, presetNote, x, y + 18 + HudConfig.PRESET_SLOTS * 30 + 4,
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
        Ui.rect(x, y, w, ROW - 2, Ui.fade(0x1AFFFFFF, hv * open));
        Ui.text(fontRendererObj, label, x + 4, y + 5, Ui.fade(Theme.text(), open), false);
        float onV = Ui.animate("toggle." + id, on ? 1f : 0f);
        Ui.toggle(x + w - 30, y + 3, onV, Ui.fade(Theme.accent(), open), Ui.fade(Theme.muted(), open),
                Ui.fade(0xFFFFFFFF, open));
        hits.add(new Hit(x, y, w, ROW - 2, toggle, null));
    }

    private void sliderRow(int x, int y, int w, String id, String label, String value, float fraction,
                           Slider slider, float open) {
        Ui.text(fontRendererObj, label, x + 4, y, Ui.fade(Theme.text(), open), false);
        Ui.text(fontRendererObj, value, x + w - fontRendererObj.getStringWidth(value) - 4, y,
                Ui.fade(Theme.muted(), open), false);
        float shown = Ui.animate("slider." + id, Math.max(0f, Math.min(1f, fraction)));
        int barY = y + 14;
        Ui.rect(x, barY, w, 4, Ui.fade(Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.2f), open));
        Ui.rect(x, barY, Math.round(w * shown), 4, Ui.fade(Theme.accent(), open));
        Ui.rect(x + Math.round(w * shown) - 3, barY - 3, 6, 10, Ui.fade(0xFFFFFFFF, open));
        hits.add(new Hit(x, barY - 6, w, 16, null, slider));
    }

    private void button(int x, int y, int w, int h, String label, String id, float open, Runnable press) {
        float hv = Ui.animate("hover." + id, hover(x, y, w, h) ? 1f : 0f);
        int fill = Ui.mix(Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.08f), Theme.accent(), 0.25f + 0.35f * hv);
        Ui.rect(x, y, w, h, Ui.fade(fill, open));
        Ui.outline(x, y, w, h, Ui.fade(Theme.accent(), open));
        Ui.textCentered(fontRendererObj, label, x + w / 2, y + (h - 8) / 2, Ui.fade(Theme.text(), open), false);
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
            scrollRow = Math.max(0, scrollRow - Integer.signum(wheel));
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
            mc.displayGuiScreen(null);
        }
    }

    @Override
    public void onGuiClosed() {
        HudConfig.get().save();
    }
}
