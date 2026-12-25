package app.voltex.hud;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiScreen;
import org.lwjgl.input.Keyboard;

import java.io.IOException;
import java.util.ArrayList;
import java.util.List;

/** The Voltex menu (Right Shift). Sidebar tabs, animated panel, sliders and theme chips. */
public final class VoltexGui extends GuiScreen {
    private static final String[] TABS = {"Modules", "Layout", "Appearance", "Motion"};
    private static final String[] MODULE_LABELS = {
            "FPS counter", "CPS counter", "WASD keys", "Ping", "Coordinates", "Speed", "Clock"};
    private static final int HEADER = 30;
    private static final int SIDEBAR = 96;
    private static final int ROW = 22;
    private static final int SLIDER_ROW = 30;
    private static final int PAD = 10;

    private final List<Hit> hits = new ArrayList<Hit>();
    private Hit dragging;
    private int tab;
    private int mouseX;
    private int mouseY;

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
        // Start the panel closed so it slides and fades in.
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

        int pw = Math.min(430, width - 16);
        int ph = Math.min(250, height - 16);
        int px = (width - pw) / 2;
        int py = (height - ph) / 2 + Math.round((1f - open) * 14f);

        Ui.rect(0, 0, width, height, Ui.fade(0x66000000, open));
        Ui.rect(px, py, pw, ph, Ui.fade(panel, open));
        Ui.outline(px, py, pw, ph, Ui.fade(accent, open));

        // Header with the V avatar.
        Ui.rect(px, py, pw, HEADER, Ui.fade(Ui.mix(panel, 0xFF000000, 0.25f), open));
        Ui.rect(px + 8, py + 7, 16, 16, Ui.fade(accent, open));
        Ui.textCentered(fontRendererObj, "V", px + 16, py + 11, Ui.fade(panel, open), false);
        Ui.text(fontRendererObj, "Voltex HUD", px + 30, py + 11, Ui.fade(Theme.text(), open), cfg.shadow);

        // Sidebar with an animated indicator.
        int sx = px;
        int sy = py + HEADER;
        int sh = ph - HEADER;
        Ui.rect(sx, sy, SIDEBAR, sh, Ui.fade(Ui.mix(panel, 0xFF000000, 0.15f), open));
        float tabPos = Ui.animate("menu.tab", tab);
        Ui.rect(sx + 2, sy + 8 + Math.round(tabPos * ROW), 3, ROW - 2, Ui.fade(accent, open));
        for (int i = 0; i < TABS.length; i++) {
            int ty = sy + 8 + i * ROW;
            boolean selected = i == tab;
            boolean hover = hover(sx + 4, ty, SIDEBAR - 8, ROW - 2);
            float h = Ui.animate("hover.tab" + i, hover ? 1f : 0f);
            Ui.rect(sx + 4, ty, SIDEBAR - 8, ROW - 2, Ui.fade(0x1AFFFFFF, h * open));
            int tc = selected ? Theme.text() : Theme.muted();
            Ui.text(fontRendererObj, TABS[i], sx + 12, ty + 6, Ui.fade(tc, open), false);
            final int index = i;
            hits.add(new Hit(sx + 4, ty, SIDEBAR - 8, ROW - 2, () -> tab = index, null));
        }
        Ui.text(fontRendererObj, "Right Shift", sx + 12, sy + sh - 14, Ui.fade(Theme.muted(), open), false);

        // Content.
        int cx = px + SIDEBAR + PAD;
        int cy = py + HEADER + PAD;
        int cw = pw - SIDEBAR - PAD * 2;
        switch (tab) {
            case 0:
                drawModules(cx, cy, cw, cfg, open);
                break;
            case 1:
                drawLayout(cx, cy, cw, open);
                break;
            case 2:
                drawAppearance(cx, cy, cw, cfg, open);
                break;
            default:
                drawMotion(cx, cy, cw, cfg, open);
                break;
        }

        Ui.text(fontRendererObj, "Changes save automatically", cx, py + ph - 14,
                Ui.fade(Theme.muted(), open), false);
    }

    /** Modules in two columns, then the two global switches. */
    private void drawModules(int x, int y, int w, HudConfig cfg, float open) {
        int colW = (w - 6) / 2;
        for (int i = 0; i < MODULE_LABELS.length; i++) {
            final int index = i;
            int cx = x + (i % 2) * (colW + 6);
            int cy = y + (i / 2) * ROW;
            toggleRow(cx, cy, colW, "mod" + i, MODULE_LABELS[i], cfg.visible[index],
                    () -> cfg.visible[index] = !cfg.visible[index], open);
        }
        int row = (MODULE_LABELS.length + 1) / 2;
        toggleRow(x, y + row * ROW + 6, colW, "bg", "Background", cfg.background,
                () -> cfg.background = !cfg.background, open);
        toggleRow(x + colW + 6, y + row * ROW + 6, colW, "shadow", "Text shadow", cfg.shadow,
                () -> cfg.shadow = !cfg.shadow, open);
    }

    private void drawLayout(int x, int y, int w, float open) {
        Ui.text(fontRendererObj, "Place the HUD anywhere on screen.", x, y, Ui.fade(Theme.muted(), open), false);
        button(x, y + 16, w, 20, "Open HUD editor", "layout.edit", open, () ->
                mc.displayGuiScreen(new HudEditorGui(this)));
        button(x, y + 44, w, 20, "Reset positions", "layout.reset", open, () -> {
            HudConfig.get().resetLayout();
            HudConfig.get().save();
        });
    }

    private void drawAppearance(int x, int y, int w, HudConfig cfg, float open) {
        Ui.text(fontRendererObj, "Theme", x, y, Ui.fade(Theme.text(), open), false);
        int chipW = (w - 8) / 3;
        int chipH = 18;
        for (int i = 0; i < Theme.NAMES.length; i++) {
            int col = i % 3;
            int row = i / 3;
            int chx = x + col * (chipW + 4);
            int chy = y + 14 + row * (chipH + 4);
            final int index = i;
            boolean selected = cfg.theme == i;
            float h = Ui.animate("hover.theme" + i, hover(chx, chy, chipW, chipH) ? 1f : 0f);
            int chipColor = Ui.mix(Theme.panelOf(i), 0xFFFFFFFF, 0.06f * h);
            Ui.rect(chx, chy, chipW, chipH, Ui.fade(chipColor, open));
            Ui.rect(chx, chy + chipH - 2, chipW, 2, Ui.fade(Theme.accentOf(i), open));
            if (selected) {
                Ui.outline(chx, chy, chipW, chipH, Ui.fade(Theme.accent(), open));
            }
            Ui.textCentered(fontRendererObj, Theme.NAMES[i], chx + chipW / 2, chy + 5,
                    Ui.fade(0xFFFFFFFF, open), false);
            hits.add(new Hit(chx, chy, chipW, chipH, () -> cfg.theme = index, null));
        }
        int sy = y + 14 + 2 * (18 + 4) + 8;
        sliderRow(x, sy, w, "opacity", "Opacity", cfg.opacity + "%",
                (cfg.opacity - HudConfig.OPACITY_MIN) / (float) (HudConfig.OPACITY_MAX - HudConfig.OPACITY_MIN),
                f -> cfg.opacity = Math.round(HudConfig.OPACITY_MIN + f * (HudConfig.OPACITY_MAX - HudConfig.OPACITY_MIN)),
                open);
        sliderRow(x, sy + SLIDER_ROW, w, "scale", "HUD scale", cfg.scale + "%",
                (cfg.scale - HudConfig.SCALE_MIN) / (float) (HudConfig.SCALE_MAX - HudConfig.SCALE_MIN),
                f -> cfg.scale = Math.round(HudConfig.SCALE_MIN + f * (HudConfig.SCALE_MAX - HudConfig.SCALE_MIN)),
                open);
    }

    private void drawMotion(int x, int y, int w, HudConfig cfg, float open) {
        toggleRow(x, y, w, "anim", "Animations", cfg.animations,
                () -> cfg.animations = !cfg.animations, open);
        sliderRow(x, y + ROW + 8, w, "speed", "Speed", String.valueOf(cfg.animSpeed),
                (cfg.animSpeed - HudConfig.SPEED_MIN) / (float) (HudConfig.SPEED_MAX - HudConfig.SPEED_MIN),
                f -> cfg.animSpeed = Math.round(HudConfig.SPEED_MIN + f * (HudConfig.SPEED_MAX - HudConfig.SPEED_MIN)),
                open);
    }

    private void toggleRow(int x, int y, int w, String id, String label, boolean on, Runnable toggle, float open) {
        boolean hover = hover(x, y, w, ROW - 2);
        float h = Ui.animate("hover." + id, hover ? 1f : 0f);
        Ui.rect(x, y, w, ROW - 2, Ui.fade(0x1AFFFFFF, h * open));
        Ui.text(fontRendererObj, label, x + 4, y + 5, Ui.fade(Theme.text(), open), false);
        float on01 = Ui.animate("toggle." + id, on ? 1f : 0f);
        Ui.toggle(x + w - 30, y + 3, on01, Ui.fade(Theme.accent(), open), Ui.fade(Theme.muted(), open),
                Ui.fade(0xFFFFFFFF, open));
        hits.add(new Hit(x, y, w, ROW - 2, toggle, null));
    }

    private void sliderRow(int x, int y, int w, String id, String label, String value, float fraction,
                           Slider slider, float open) {
        Ui.text(fontRendererObj, label, x + 4, y, Ui.fade(Theme.text(), open), false);
        Ui.text(fontRendererObj, value, x + w - fontRendererObj.getStringWidth(value) - 4, y,
                Ui.fade(Theme.muted(), open), false);
        float f = Math.max(0f, Math.min(1f, fraction));
        float shown = Ui.animate("slider." + id, f);
        int barY = y + 14;
        Ui.rect(x, barY, w, 4, Ui.fade(Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.2f), open));
        Ui.rect(x, barY, Math.round(w * shown), 4, Ui.fade(Theme.accent(), open));
        int knobX = x + Math.round(w * shown) - 3;
        Ui.rect(knobX, barY - 3, 6, 10, Ui.fade(0xFFFFFFFF, open));
        hits.add(new Hit(x, barY - 6, w, 16, null, slider));
    }

    private void button(int x, int y, int w, int h, String label, String id, float open, Runnable press) {
        boolean hover = hover(x, y, w, h);
        float t = Ui.animate("hover." + id, hover ? 1f : 0f);
        int fill = Ui.mix(Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.08f), Theme.accent(), 0.25f + 0.35f * t);
        Ui.rect(x, y, w, h, Ui.fade(fill, open));
        Ui.outline(x, y, w, h, Ui.fade(Theme.accent(), open));
        Ui.textCentered(fontRendererObj, label, x + w / 2, y + (h - 8) / 2, Ui.fade(Theme.text(), open), false);
        hits.add(new Hit(x, y, w, h, press, null));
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
    }

    @Override
    protected void mouseClickMove(int mx, int my, int button, long timeSinceLastClick) {
        if (dragging != null) {
            applySlider(dragging, mx);
        }
    }

    @Override
    protected void mouseReleased(int mx, int my, int state) {
        dragging = null;
    }

    private static void applySlider(Hit hit, int mx) {
        float f = (mx - hit.x) / (float) Math.max(1, hit.w);
        hit.slider.set(Math.max(0f, Math.min(1f, f)));
    }

    @Override
    protected void keyTyped(char typedChar, int keyCode) throws IOException {
        if (keyCode == 1 || keyCode == VoltexHudMod.openKeyCode() || keyCode == Keyboard.KEY_RSHIFT) {
            mc.displayGuiScreen(null);
        }
    }

    @Override
    public void onGuiClosed() {
        HudConfig.get().save();
    }
}
