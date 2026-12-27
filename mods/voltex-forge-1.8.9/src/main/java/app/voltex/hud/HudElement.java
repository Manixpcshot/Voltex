package app.voltex.hud;

import net.minecraft.client.Minecraft;
import net.minecraft.client.entity.EntityPlayerSP;
import net.minecraft.client.gui.FontRenderer;
import net.minecraft.client.gui.ScaledResolution;
import net.minecraft.client.network.NetworkPlayerInfo;
import net.minecraft.client.renderer.GlStateManager;
import net.minecraft.client.resources.I18n;
import net.minecraft.client.settings.GameSettings;
import net.minecraft.client.settings.KeyBinding;
import net.minecraft.entity.player.InventoryPlayer;
import net.minecraft.item.ItemArmor;
import net.minecraft.item.ItemStack;
import net.minecraft.potion.PotionEffect;
import net.minecraft.client.multiplayer.ServerData;
import org.lwjgl.input.Keyboard;

import java.text.SimpleDateFormat;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Collection;
import java.util.Date;
import java.util.Deque;
import java.util.List;
import java.util.Locale;

/**
 * The HUD widgets. Positions are stored as fractions of the free screen space.
 * The enum order is part of the saved config: append new entries only.
 */
enum HudElement {
    FPS("FPS counter", "Frames per second"),
    CPS("CPS counter", "Left and right clicks per second"),
    WASD("WASD keys", "Movement keys with a space bar"),
    PING("Ping", "Your network latency"),
    COORDS("Coordinates", "Your block position"),
    SPEED("Speed", "Horizontal speed in blocks per second"),
    CLOCK("Clock", "Real time, 24-hour clock"),
    ARMOR("Armor", "Total armor points, 0 to 20"),
    POTIONS("Potion effects", "Active effects and time left"),
    COMPASS("Compass", "The way you are facing"),
    SERVER("Server", "The server you are connected to"),
    WORLD_TIME("World time", "In-game clock");

    /** Shown by default. Others are opt-in from the menu. */
    static final boolean[] DEFAULT_VISIBLE = {
            true, true, true, false, false, false, false, false, false, false, false, false};

    private static final long WINDOW_MS = 1000L;
    private static final int PAD = 4;
    /** Badlion-style keystrokes: square keys, a small gap, and a full-width space bar. */
    private static final int KEY = 18;
    private static final int KEY_GAP = 2;
    private static final int SPACE_H = 12;
    private static final int MAX_POTIONS = 8;
    private static final String[] DIRECTIONS = {"S", "SW", "W", "NW", "N", "NE", "E", "SE"};
    private static final SimpleDateFormat CLOCK_FORMAT = new SimpleDateFormat("HH:mm", Locale.ROOT);
    private static final Deque<Long> CLICKS = new ArrayDeque<Long>();

    private static boolean speedReady;
    private static double lastX;
    private static double lastZ;
    private static double bps;

    private final String label;
    private final String description;

    HudElement(String label, String description) {
        this.label = label;
        this.description = description;
    }

    String label() {
        return label;
    }

    String description() {
        return description;
    }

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

    /** Text lines for every element except WASD. */
    private String[] lines() {
        Minecraft mc = Minecraft.getMinecraft();
        switch (this) {
            case FPS:
                return new String[]{(HudConfig.get().fpsLabel ? "FPS " : "") + Minecraft.getDebugFPS()};
            case CPS:
                return new String[]{"CPS " + cps()};
            case PING:
                return new String[]{ping(mc)};
            case COORDS:
                if (mc.thePlayer == null) {
                    return new String[]{"XYZ --"};
                }
                return new String[]{"XYZ " + (int) Math.floor(mc.thePlayer.posX) + " "
                        + (int) Math.floor(mc.thePlayer.posY) + " "
                        + (int) Math.floor(mc.thePlayer.posZ)};
            case SPEED:
                return new String[]{String.format(Locale.ROOT, "%.1f BPS", bps)};
            case CLOCK:
                return new String[]{CLOCK_FORMAT.format(new Date())};
            case ARMOR:
                return new String[]{"Armor " + armorPoints(mc)};
            case POTIONS:
                return potionLines(mc);
            case COMPASS:
                return new String[]{compass(mc)};
            case SERVER:
                return new String[]{server(mc)};
            case WORLD_TIME:
                return new String[]{worldTime(mc)};
            default:
                return new String[]{""};
        }
    }

    private static String ping(Minecraft mc) {
        if (mc.getNetHandler() == null || mc.thePlayer == null) {
            return "Ping --";
        }
        NetworkPlayerInfo info = mc.getNetHandler().getPlayerInfo(mc.thePlayer.getUniqueID());
        if (info == null) {
            return "Ping --";
        }
        return "Ping " + info.getResponseTime() + " ms";
    }

    /** Sum of the armor points each worn armor piece gives (the same value the armor bar shows). */
    private static int armorPoints(Minecraft mc) {
        if (mc.thePlayer == null) {
            return 0;
        }
        int total = 0;
        InventoryPlayer inv = mc.thePlayer.inventory;
        for (ItemStack stack : inv.armorInventory) {
            if (stack != null && stack.getItem() instanceof ItemArmor) {
                total += ((ItemArmor) stack.getItem()).damageReduceAmount;
            }
        }
        return total;
    }

    private static String[] potionLines(Minecraft mc) {
        if (mc.thePlayer == null) {
            return new String[]{"No effects"};
        }
        Collection<PotionEffect> effects = mc.thePlayer.getActivePotionEffects();
        if (effects.isEmpty()) {
            return new String[]{"No effects"};
        }
        List<String> lines = new ArrayList<String>();
        for (PotionEffect effect : effects) {
            if (lines.size() == MAX_POTIONS) {
                lines.add("+" + (effects.size() - MAX_POTIONS) + " more");
                break;
            }
            String name = I18n.format(effect.getEffectName());
            int level = effect.getAmplifier() + 1;
            int seconds = effect.getDuration() / 20;
            lines.add(name + " " + level + "  " + String.format(Locale.ROOT, "%d:%02d", seconds / 60, seconds % 60));
        }
        return lines.toArray(new String[0]);
    }

    private static String compass(Minecraft mc) {
        if (mc.thePlayer == null) {
            return "Facing --";
        }
        // Minecraft yaw 0 is south (+Z); the 8 compass points are 45 degrees apart.
        float yaw = mc.thePlayer.rotationYaw;
        int degrees = (int) (((yaw % 360) + 360) % 360);
        int index = (int) Math.floor(((degrees + 22.5) % 360) / 45.0);
        return "Facing " + DIRECTIONS[index % DIRECTIONS.length] + " " + degrees + "\u00b0";
    }

    private static String server(Minecraft mc) {
        ServerData data = mc.getCurrentServerData();
        if (data != null) {
            return data.serverIP;
        }
        return mc.isSingleplayer() ? "Singleplayer" : "Not connected";
    }

    /** World time: tick 0 is 06:00, and one in-game hour is 1000 ticks. */
    private static String worldTime(Minecraft mc) {
        if (mc.theWorld == null) {
            return "Time --";
        }
        long t = mc.theWorld.getWorldTime() % 24000L;
        long shifted = (t + 6000L) % 24000L;
        int hour = (int) (shifted / 1000L);
        int minute = (int) ((shifted % 1000L) * 60L / 1000L);
        return String.format(Locale.ROOT, "Time %02d:%02d", hour, minute);
    }

    int width(FontRenderer font) {
        if (this == WASD) {
            return 3 * KEY + 2 * KEY_GAP;
        }
        int widest = 0;
        for (String line : lines()) {
            widest = Math.max(widest, font.getStringWidth(line));
        }
        return widest + PAD * 2;
    }

    int height(FontRenderer font) {
        if (this == WASD) {
            return 2 * KEY + 2 * KEY_GAP + SPACE_H;
        }
        int n = lines().length;
        return n * font.FONT_HEIGHT + (n - 1) + PAD * 2 - 2;
    }

    /** This element's own size in percent. */
    int scale() {
        return HudConfig.get().scales[ordinal()];
    }

    /** Width and height after the element's own scale, in unscaled coordinates. */
    int scaledWidth(FontRenderer font) {
        return Math.round(width(font) * scale() / 100f);
    }

    int scaledHeight(FontRenderer font) {
        return Math.round(height(font) * scale() / 100f);
    }

    /** Top-left position in unscaled coordinates, keeping the whole element on screen. */
    static int[] place(HudElement element, int unscaledW, int unscaledH, FontRenderer font) {
        HudConfig c = HudConfig.get();
        int i = element.ordinal();
        int maxX = Math.max(0, unscaledW - element.scaledWidth(font));
        int maxY = Math.max(0, unscaledH - element.scaledHeight(font));
        return new int[]{Math.round(c.posX[i] * maxX), Math.round(c.posY[i] * maxY)};
    }

    /** Draws the element with its top-left corner at (x, y), in unscaled coordinates. */
    void drawAt(FontRenderer font, int x, int y) {
        float es = scale() / 100f;
        GlStateManager.pushMatrix();
        GlStateManager.translate(x, y, 0f);
        GlStateManager.scale(es, es, 1f);
        draw(font, 0, 0);
        GlStateManager.popMatrix();
    }

    /** Draws the element in its own local coordinates. Use drawAt to place it. */
    void draw(FontRenderer font, int x, int y) {
        HudConfig c = HudConfig.get();
        if (this == WASD) {
            drawKeystrokes(font, x, y, c);
            return;
        }
        int[] pal = Theme.current();
        String[] lines = lines();
        if (c.background) {
            Ui.glass(x, y, width(font), height(font), Theme.panel(), c.opacity / 100f, 1f);
        }
        int textColor = pal[2];
        if (this == FPS && c.fpsColor) {
            int fps = Minecraft.getDebugFPS();
            textColor = fps >= 60 ? 0xFF4ADE80 : fps >= 30 ? 0xFFFBBF24 : 0xFFF87171;
        }
        for (int i = 0; i < lines.length; i++) {
            Ui.text(font, lines[i], x + PAD, y + PAD - 1 + i * (font.FONT_HEIGHT + 1), textColor, c.shadow);
        }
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
            element.drawAt(font, p[0], p[1]);
        }
        GlStateManager.popMatrix();
    }

    static FontRenderer font() {
        return Minecraft.getMinecraft().fontRendererObj;
    }
}
