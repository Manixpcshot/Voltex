package app.voltex.hud;

import net.minecraft.client.Minecraft;
import net.minecraft.client.entity.EntityPlayerSP;
import net.minecraft.client.settings.GameSettings;
import net.minecraft.client.settings.KeyBinding;
import net.minecraft.client.gui.FontRenderer;
import net.minecraft.client.gui.ScaledResolution;
import net.minecraft.client.network.NetworkPlayerInfo;
import net.minecraft.client.renderer.GlStateManager;

import org.lwjgl.input.Keyboard;

import java.text.SimpleDateFormat;
import java.util.ArrayDeque;
import java.util.Date;
import java.util.Deque;
import java.util.Locale;

/**
 * The HUD widgets. Positions are stored as fractions of the free screen space.
 * The enum order is part of the saved config layout: append new entries only.
 */
enum HudElement {
    FPS, CPS, WASD, PING, COORDS, SPEED, CLOCK;

    /** Shown by default. Others are opt-in from the menu. */
    static final boolean[] DEFAULT_VISIBLE = {true, true, true, false, false, false, false};

    private static final long WINDOW_MS = 1000L;
    private static final int PAD = 4;
    /** Badlion-style keystrokes: square keys, a small gap, and a full-width space bar. */
    private static final int KEY = 18;
    private static final int KEY_GAP = 2;
    private static final int SPACE_H = 12;
    private static final Deque<Long> CLICKS = new ArrayDeque<Long>();

    private static boolean speedReady;
    private static double lastX;
    private static double lastZ;
    private static double bps;

    String key() {
        return name().toLowerCase(Locale.ROOT);
    }

    /** Called once per mouse-button press (not per tick). */
    static void recordClick() {
        long now = System.currentTimeMillis();
        CLICKS.addLast(now);
        // Prune here too: when the CPS element is hidden, cps() never runs and the list would grow forever.
        pruneClicks(now);
    }

    static int cps() {
        pruneClicks(System.currentTimeMillis());
        return CLICKS.size();
    }

    private static void pruneClicks(long now) {
        while (!CLICKS.isEmpty() && now - CLICKS.peekFirst() > WINDOW_MS) {
            CLICKS.pollFirst();
        }
    }

    /** Called every client tick. Speed is measured in blocks per second on the ground plane. */
    static void tickPlayer(EntityPlayerSP player) {
        if (player == null) {
            speedReady = false;
            return;
        }
        if (speedReady) {
            double dx = player.posX - lastX;
            double dz = player.posZ - lastZ;
            // A jump of more than 10 blocks in one tick is a teleport, not movement.
            bps = Math.sqrt(dx * dx + dz * dz) * 20.0;
            if (bps > 200.0) {
                bps = 0.0;
            }
        }
        lastX = player.posX;
        lastZ = player.posZ;
        speedReady = true;
    }

    private static String ping() {
        Minecraft mc = Minecraft.getMinecraft();
        if (mc.getNetHandler() == null || mc.thePlayer == null) {
            return "Ping --";
        }
        NetworkPlayerInfo info = mc.getNetHandler().getPlayerInfo(mc.thePlayer.getUniqueID());
        if (info == null) {
            return "Ping --";
        }
        return "Ping " + info.getResponseTime() + " ms";
    }

    private String text() {
        Minecraft mc = Minecraft.getMinecraft();
        switch (this) {
            case FPS:
                return "FPS " + Minecraft.getDebugFPS();
            case CPS:
                return "CPS " + cps();
            case PING:
                return ping();
            case COORDS:
                if (mc.thePlayer == null) {
                    return "XYZ --";
                }
                return "XYZ " + (int) Math.floor(mc.thePlayer.posX) + " "
                        + (int) Math.floor(mc.thePlayer.posY) + " "
                        + (int) Math.floor(mc.thePlayer.posZ);
            case SPEED:
                return String.format(Locale.ROOT, "%.1f BPS", bps);
            case CLOCK:
                return new SimpleDateFormat("HH:mm", Locale.ROOT).format(new Date());
            default:
                return "";
        }
    }

    int width(FontRenderer font) {
        if (this == WASD) {
            return 3 * KEY + 2 * KEY_GAP;
        }
        return font.getStringWidth(text()) + PAD * 2;
    }

    int height(FontRenderer font) {
        if (this == WASD) {
            return 2 * KEY + 2 * KEY_GAP + SPACE_H;
        }
        return font.FONT_HEIGHT + PAD * 2 - 2;
    }

    /** Top-left position in unscaled coordinates. */
    static int[] place(HudElement element, int unscaledW, int unscaledH, FontRenderer font) {
        HudConfig c = HudConfig.get();
        int i = element.ordinal();
        int maxX = Math.max(0, unscaledW - element.width(font));
        int maxY = Math.max(0, unscaledH - element.height(font));
        return new int[]{Math.round(c.posX[i] * maxX), Math.round(c.posY[i] * maxY)};
    }

    void draw(FontRenderer font, int x, int y) {
        HudConfig c = HudConfig.get();
        int[] pal = Theme.current();
        int w = width(font);
        int h = height(font);
        if (this == WASD) {
            drawKeystrokes(font, x, y, c);
            return;
        }
        if (c.background) {
            Ui.rect(x, y, w, h, Theme.panelWithOpacity());
        }
        Ui.text(font, text(), x + PAD, y + PAD - 1, pal[2], c.shadow);
    }

    /**
     * Badlion-style keystrokes. W sits above A S D, and the space bar sits below.
     * Labels and key states come from the player's movement bindings, so a
     * rebound key shows its own name. A pressed key turns white with dark text.
     */
    private static void drawKeystrokes(FontRenderer font, int x, int y, HudConfig c) {
        GameSettings settings = Minecraft.getMinecraft().gameSettings;
        int step = KEY + KEY_GAP;
        int alpha = Math.round(c.opacity * 255f / 100f);
        int idle = (alpha << 24);
        int pressed = 0xFFFFFFFF;

        drawKey(font, x + step, y, KEY, KEY, settings.keyBindForward, idle, pressed, c);
        drawKey(font, x, y + step, KEY, KEY, settings.keyBindLeft, idle, pressed, c);
        drawKey(font, x + step, y + step, KEY, KEY, settings.keyBindBack, idle, pressed, c);
        drawKey(font, x + 2 * step, y + step, KEY, KEY, settings.keyBindRight, idle, pressed, c);
        drawKey(font, x, y + 2 * step, 3 * KEY + 2 * KEY_GAP, SPACE_H, settings.keyBindJump, idle, pressed, c);
    }

    private static void drawKey(FontRenderer font, int x, int y, int w, int h, KeyBinding binding,
                                int idle, int pressed, HudConfig c) {
        boolean down = binding.isKeyDown();
        int fill = down ? pressed : (c.background ? idle : 0);
        if (fill != 0) {
            Ui.rect(x, y, w, h, fill);
        }
        String label = keyLabel(binding);
        int textColor = down ? 0xFF000000 : Theme.current()[2];
        int tx = x + (w - font.getStringWidth(label)) / 2;
        int ty = y + (h - font.FONT_HEIGHT) / 2 + 1;
        Ui.text(font, label, tx, ty, textColor, !down && c.shadow);
    }

    private static String keyLabel(KeyBinding binding) {
        int code = binding.getKeyCode();
        if (code == 0) {
            return "-";
        }
        String name = Keyboard.getKeyName(code);
        return name == null ? "?" : name.toUpperCase(Locale.ROOT);
    }

    /** Draws every visible element at the user's scale. Used by the in-game overlay. */
    static void renderAll(FontRenderer font, ScaledResolution res) {
        HudConfig c = HudConfig.get();
        float s = c.scale / 100f;
        int uw = Math.round(res.getScaledWidth() / s);
        int uh = Math.round(res.getScaledHeight() / s);
        GlStateManager.pushMatrix();
        GlStateManager.scale(s, s, 1f);
        for (HudElement element : values()) {
            if (!c.visible[element.ordinal()]) {
                continue;
            }
            int[] p = place(element, uw, uh, font);
            element.draw(font, p[0], p[1]);
        }
        GlStateManager.popMatrix();
    }

    static FontRenderer font() {
        return Minecraft.getMinecraft().fontRendererObj;
    }
}
