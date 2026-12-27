package app.voltex.hud;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.FontRenderer;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.ScaledResolution;

import net.minecraft.client.renderer.GlStateManager;
import org.lwjgl.opengl.GL11;

import java.util.HashMap;
import java.util.Map;

/**
 * Drawing helpers, glass surfaces and a small animation system.
 * Glass is built from layered translucent bands: a soft shadow, a body that is
 * lighter at the top, a sheen over the upper third, and a bright top rim.
 * The graphics quality setting decides how many of those layers are drawn.
 */
final class Ui {
    static final int QUALITY_LOW = 0;
    static final int QUALITY_BALANCED = 1;
    static final int QUALITY_HIGH = 2;

    private static final Map<String, Float> VALUES = new HashMap<String, Float>();
    private static final Map<String, Long> STARTS = new HashMap<String, Long>();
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

    static float value(String key, float fallback) {
        Float current = VALUES.get(key);
        return current == null ? fallback : current;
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

    /** Current quality level from the config. */
    static int quality() {
        return HudConfig.get().quality;
    }

    /** Vertical colour ramp. Fewer bands at lower quality. */
    static void gradient(int x, int y, int w, int h, int top, int bottom) {
        if (w <= 0 || h <= 0) {
            return;
        }
        int cap = quality() == QUALITY_HIGH ? 36 : quality() == QUALITY_BALANCED ? 8 : 1;
        int bands = Math.min(h, cap);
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
        if (quality() == QUALITY_HIGH) {
            for (int i = 3; i >= 1; i--) {
                rect(x - i, y - i + 2, w + i * 2, h + i * 2, fade(0x26000000, open));
            }
        }
        surface(x, y, w, h, tint, alpha, open);
    }

    /** Glass without a shadow. Use for cards and rows. Solid panels skip the layers entirely. */
    static void surface(int x, int y, int w, int h, int tint, float alpha, float open) {
        if (w <= 2 || h <= 2) {
            return;
        }
        float a = Math.max(0f, Math.min(1f, alpha)) * open;
        if (a <= 0f) {
            return;
        }
        if (HudConfig.get().solid) {
            rect(x, y, w, h, fade(tint, a));
            return;
        }
        int top = fade(mix(tint, 0xFFFFFFFF, 0.14f), a * 0.92f);
        int bottom = fade(mix(tint, 0xFF000000, 0.20f), a * 0.96f);
        gradient(x, y, w, h, top, bottom);
        if (quality() != QUALITY_LOW) {
            rect(x + 1, y + 1, w - 2, h / 3, fade(0x14FFFFFF, open));
        }
        rect(x, y, w, 1, fade(0x9AFFFFFF, open));
        rect(x, y + h - 1, w, 1, fade(0x33000000, open));
        rect(x, y, 1, h, fade(0x38FFFFFF, open));
        rect(x + w - 1, y, 1, h, fade(0x38FFFFFF, open));
    }

    /** Scrollbar: a thin track and a thumb sized to the visible part of the content. */
    static void scrollbar(int x, int y, int h, int viewH, int contentH, float offset, int color, float open) {
        if (contentH <= viewH || viewH <= 0) {
            return;
        }
        rect(x, y, 3, h, fade(0x22FFFFFF, open));
        int thumb = Math.max(20, h * viewH / contentH);
        float progress = offset / (float) (contentH - viewH);
        int thumbY = y + Math.round((h - thumb) * Math.max(0f, Math.min(1f, progress)));
        rect(x, thumbY, 3, thumb, fade(color, open));
    }

    /** Limits drawing to a rectangle (scaled GUI units). Pair with clipEnd(). */
    static void clipBegin(int x, int y, int w, int h) {
        // A negative size is invalid for glScissor and fills the log with GL errors every frame.
        // On a very small window the body can have no room, so draw nothing there.
        if (w <= 0 || h <= 0) {
            clipEnd();
            return;
        }
        Minecraft mc = Minecraft.getMinecraft();
        int sf = new ScaledResolution(mc).getScaleFactor();
        GL11.glEnable(GL11.GL_SCISSOR_TEST);
        GL11.glScissor(Math.max(0, x * sf), Math.max(0, mc.displayHeight - (y + h) * sf), w * sf, h * sf);
    }

    static void clipEnd() {
        GL11.glDisable(GL11.GL_SCISSOR_TEST);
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

    /** A filled disc drawn row by row. Used for soft background glows. */
    static void disc(int cx, int cy, int r, int color) {
        if (r <= 0) {
            return;
        }
        for (int dy = -r; dy <= r; dy += 2) {
            int half = (int) Math.sqrt((double) (r * r - dy * dy));
            rect(cx - half, cy + dy, half * 2, 2, color);
        }
    }

    /** Soft radial glow: stacked discs with rising alpha. Skipped on Low quality. */
    static void glow(int cx, int cy, int r, int color, float open) {
        if (quality() == QUALITY_LOW || open <= 0f) {
            return;
        }
        int rings = quality() == QUALITY_HIGH ? 6 : 3;
        for (int i = rings; i >= 1; i--) {
            float k = i / (float) rings;
            disc(cx, cy, Math.round(r * k), fade(color, (1f - k) * 0.22f * open + 0.02f));
        }
    }

    /** The Voltex mark: a gradient tile with a V. */
    static void brandMark(int x, int y, int size, int accent, float open) {
        gradient(x, y, size, size, fade(accent, open), fade(mix(accent, 0xFF000000, 0.45f), open));
        outline(x, y, size, size, fade(0x44FFFFFF, open));
        textCentered(Minecraft.getMinecraft().fontRendererObj, "V", x + size / 2,
                y + (size - 8) / 2, fade(0xFFFFFFFF, open), false);
    }

    /**
     * Time-based reveal from 0 to 1 with an ease-out curve, so a screen opens in
     * about durationMs with a soft deceleration. Call restart(key) when it opens.
     */
    static float reveal(String key, long durationMs) {
        Long start = STARTS.get(key);
        if (start == null) {
            start = System.currentTimeMillis();
            STARTS.put(key, start);
        }
        float t = Math.min(1f, (System.currentTimeMillis() - start) / (float) durationMs);
        float inv = 1f - t;
        return 1f - inv * inv * inv;
    }

    static void restart(String key) {
        STARTS.remove(key);
    }

    /** Horizontal gradient, left to right. */
    static void hgradient(int x, int y, int w, int h, int left, int right) {
        if (w <= 0 || h <= 0) {
            return;
        }
        int cap = quality() == QUALITY_HIGH ? 36 : quality() == QUALITY_BALANCED ? 8 : 1;
        int bands = Math.min(w, cap);
        for (int b = 0; b < bands; b++) {
            int x0 = x + b * w / bands;
            int x1 = x + (b + 1) * w / bands;
            if (x1 > x0) {
                rect(x0, y, x1 - x0, h, mix(left, right, b / (float) Math.max(1, bands - 1)));
            }
        }
    }

    /** Soft halo around a panel: a few faint layers that fade out. Skipped on Low quality. */
    static void halo(int x, int y, int w, int h, int color, float open) {
        if (quality() == QUALITY_LOW || open <= 0f) {
            return;
        }
        int layers = quality() == QUALITY_HIGH ? 5 : 2;
        for (int i = layers; i >= 1; i--) {
            float a = (layers + 1 - i) * 0.012f * open;
            rect(x - i * 3, y - i * 3, w + i * 6, h + i * 6, fade(color, a));
        }
    }

    /** Text at a larger size. Scales the matrix, so the font is drawn sharp. */
    static void title(FontRenderer font, String s, int x, int y, int color, float scale) {
        GlStateManager.pushMatrix();
        GlStateManager.translate(x, y, 0f);
        GlStateManager.scale(scale, scale, 1f);
        font.drawStringWithShadow(s, 0, 0, color);
        GlStateManager.popMatrix();
    }

    /** Text with a colour that runs from `from` to `to` across its letters. */
    static void gradientText(FontRenderer font, String s, int x, int y, int from, int to, float scale) {
        GlStateManager.pushMatrix();
        GlStateManager.translate(x, y, 0f);
        GlStateManager.scale(scale, scale, 1f);
        int cx = 0;
        for (int i = 0; i < s.length(); i++) {
            String ch = String.valueOf(s.charAt(i));
            float k = s.length() <= 1 ? 0f : i / (float) (s.length() - 1);
            font.drawStringWithShadow(ch, cx, 0, mix(from, to, k));
            cx += font.getCharWidth(s.charAt(i));
        }
        GlStateManager.popMatrix();
    }

    /** A slow 0..1 pulse, for glows that breathe. */
    static float pulse(long periodMs) {
        double phase = (System.currentTimeMillis() % periodMs) / (double) periodMs;
        return (float) (0.5 + 0.5 * Math.sin(phase * Math.PI * 2));
    }
}
