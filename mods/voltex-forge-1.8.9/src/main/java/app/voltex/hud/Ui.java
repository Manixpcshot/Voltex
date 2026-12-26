package app.voltex.hud;

import net.minecraft.client.gui.FontRenderer;
import net.minecraft.client.gui.Gui;

import java.util.HashMap;
import java.util.Map;

/**
 * Drawing helpers, liquid-glass surfaces and a small animation system.
 * Glass is built from layered translucent bands: a soft shadow, a body that is
 * lighter at the top, a sheen over the upper third, and a bright rim that is
 * strongest on the top edge, the way light catches the edge of real glass.
 */
final class Ui {
    private static final Map<String, Float> VALUES = new HashMap<String, Float>();
    private static long last = System.nanoTime();
    private static float dt = 0f;

    private Ui() {
    }

    /** Call once at the start of each animated frame. */
    static void beginFrame() {
        long now = System.nanoTime();
        dt = Math.min(0.1f, (now - last) / 1_000_000_000f);
        last = now;
    }

    static void set(String key, float value) {
        VALUES.put(key, value);
    }

    /** Moves the value for key toward target; returns the new value. */
    static float animate(String key, float target) {
        HudConfig c = HudConfig.get();
        float speed = c.animations ? 1.5f + c.animSpeed * 1.2f : 1000f;
        Float current = VALUES.get(key);
        float value = current == null ? target : current;
        float k = 1f - (float) Math.exp(-dt * speed);
        value += (target - value) * k;
        if (Math.abs(target - value) < 0.002f) {
            value = target;
        }
        VALUES.put(key, value);
        return value;
    }

    static void rect(int x, int y, int w, int h, int color) {
        if (w <= 0 || h <= 0) {
            return;
        }
        Gui.drawRect(x, y, x + w, y + h, color);
    }

    static void outline(int x, int y, int w, int h, int color) {
        rect(x, y, w, 1, color);
        rect(x, y + h - 1, w, 1, color);
        rect(x, y, 1, h, color);
        rect(x + w - 1, y, 1, h, color);
    }

    static void text(FontRenderer font, String s, int x, int y, int color, boolean shadow) {
        if (shadow) {
            font.drawStringWithShadow(s, x, y, color);
        } else {
            font.drawString(s, x, y, color);
        }
    }

    static void textCentered(FontRenderer font, String s, int cx, int y, int color, boolean shadow) {
        text(font, s, cx - font.getStringWidth(s) / 2, y, color, shadow);
    }

    /** Switch: 24x12 track with a sliding knob. on is 0..1. */
    static void toggle(int x, int y, float on, int onColor, int offColor, int knobColor) {
        rect(x, y, 24, 12, mix(offColor, onColor, on));
        rect(x + 2 + Math.round(on * 14f), y + 2, 8, 8, knobColor);
    }

    /** Vertical colour ramp, drawn as bands so it needs no custom GL code. */
    static void gradient(int x, int y, int w, int h, int top, int bottom) {
        if (w <= 0 || h <= 0) {
            return;
        }
        int bands = Math.min(h, 36);
        for (int b = 0; b < bands; b++) {
            int y0 = y + b * h / bands;
            int y1 = y + (b + 1) * h / bands;
            if (y1 > y0) {
                rect(x, y0, w, y1 - y0, mix(top, bottom, b / (float) Math.max(1, bands - 1)));
            }
        }
    }

    /** Glass with a soft drop shadow. Use for floating windows and HUD widgets. */
    static void glass(int x, int y, int w, int h, int tint, float alpha, float open) {
        for (int i = 3; i >= 1; i--) {
            rect(x - i, y - i + 2, w + i * 2, h + i * 2, fade(0x26000000, open));
        }
        surface(x, y, w, h, tint, alpha, open);
    }

    /** Glass without a shadow. Use for cards and rows that sit inside a window. */
    static void surface(int x, int y, int w, int h, int tint, float alpha, float open) {
        if (w <= 2 || h <= 2) {
            return;
        }
        float a = Math.max(0f, Math.min(1f, alpha)) * open;
        if (a <= 0f) {
            return;
        }
        int top = fade(mix(tint, 0xFFFFFFFF, 0.14f), a * 0.92f);
        int bottom = fade(mix(tint, 0xFF000000, 0.20f), a * 0.96f);
        gradient(x, y, w, h, top, bottom);
        rect(x + 1, y + 1, w - 2, h / 3, fade(0x14FFFFFF, open));
        rect(x, y, w, 1, fade(0x9AFFFFFF, open));
        rect(x, y + h - 1, w, 1, fade(0x33000000, open));
        rect(x, y, 1, h, fade(0x38FFFFFF, open));
        rect(x + w - 1, y, 1, h, fade(0x38FFFFFF, open));
    }

    /** Multiplies the colour's alpha by a (0..1). Keeps at least alpha 4, or the font would draw opaque. */
    static int fade(int color, float a) {
        float k = Math.max(0f, Math.min(1f, a));
        int alpha = Math.max(4, Math.round(((color >>> 24) & 0xFF) * k));
        return (alpha << 24) | (color & 0xFFFFFF);
    }

    static int mix(int a, int b, float t) {
        float k = Math.max(0f, Math.min(1f, t));
        int aa = lerp((a >>> 24) & 0xFF, (b >>> 24) & 0xFF, k);
        int rr = lerp((a >>> 16) & 0xFF, (b >>> 16) & 0xFF, k);
        int gg = lerp((a >>> 8) & 0xFF, (b >>> 8) & 0xFF, k);
        int bb = lerp(a & 0xFF, b & 0xFF, k);
        return (aa << 24) | (rr << 16) | (gg << 8) | bb;
    }

    private static int lerp(int a, int b, float k) {
        return Math.round(a + (b - a) * k);
    }
}
