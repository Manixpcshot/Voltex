package app.voltex.hud;

import net.minecraft.client.Minecraft;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.Properties;

/** All Voltex HUD options, stored in config/voltex-hud.properties. */
public final class HudConfig {
    public static final int OPACITY_MIN = 20;
    public static final int OPACITY_MAX = 100;
    public static final int SCALE_MIN = 50;
    public static final int SCALE_MAX = 150;
    public static final int SPEED_MIN = 1;
    public static final int SPEED_MAX = 10;

    private static final HudConfig INSTANCE = new HudConfig();

    /** Per element (indexed by HudElement ordinal). */
    public final boolean[] visible = HudElement.DEFAULT_VISIBLE.clone();
    /** Top-left corner as a fraction of the free space on screen (0..1). */
    public final float[] posX = new float[HudElement.values().length];
    public final float[] posY = new float[HudElement.values().length];

    public boolean background = true;
    public boolean shadow = true;
    public int theme = 0;
    public int opacity = 75;
    public int scale = 100;
    public boolean animations = true;
    public int animSpeed = 5;

    private HudConfig() {
        for (int i = 0; i < posX.length; i++) {
            posX[i] = 0.01f + 0.2f * (i / 4);
            posY[i] = 0.01f + 0.06f * (i % 4);
        }
    }

    public static HudConfig get() {
        return INSTANCE;
    }

    private static File file() {
        return new File(new File(Minecraft.getMinecraft().mcDataDir, "config"), "voltex-hud.properties");
    }

    public void resetLayout() {
        for (HudElement element : HudElement.values()) {
            int i = element.ordinal();
            visible[i] = HudElement.DEFAULT_VISIBLE[i];
            posX[i] = 0.01f + 0.2f * (i / 4);
            posY[i] = 0.01f + 0.06f * (i % 4);
        }
    }

    public static void load() {
        File file = file();
        if (!file.isFile()) {
            return;
        }
        Properties props = new Properties();
        try (InputStream in = new FileInputStream(file)) {
            props.load(in);
        } catch (IOException ignored) {
            return;
        }
        HudConfig c = INSTANCE;
        for (HudElement element : HudElement.values()) {
            int i = element.ordinal();
            String key = element.key();
            c.visible[i] = bool(props, key, HudElement.DEFAULT_VISIBLE[i]);
            c.posX[i] = clampF(num(props, key + ".x", c.posX[i]));
            c.posY[i] = clampF(num(props, key + ".y", c.posY[i]));
        }
        c.background = bool(props, "bg", true);
        c.shadow = bool(props, "shadow", true);
        c.theme = clampInt(intOf(props, "theme", 0), 0, Theme.NAMES.length - 1);
        c.opacity = clampInt(intOf(props, "opacity", 75), OPACITY_MIN, OPACITY_MAX);
        c.scale = clampInt(intOf(props, "scale", 100), SCALE_MIN, SCALE_MAX);
        c.animations = bool(props, "anim", true);
        c.animSpeed = clampInt(intOf(props, "animSpeed", 5), SPEED_MIN, SPEED_MAX);
    }

    public void save() {
        Properties props = new Properties();
        for (HudElement element : HudElement.values()) {
            int i = element.ordinal();
            String key = element.key();
            props.setProperty(key, Boolean.toString(visible[i]));
            props.setProperty(key + ".x", Float.toString(posX[i]));
            props.setProperty(key + ".y", Float.toString(posY[i]));
        }
        props.setProperty("bg", Boolean.toString(background));
        props.setProperty("shadow", Boolean.toString(shadow));
        props.setProperty("theme", Integer.toString(theme));
        props.setProperty("opacity", Integer.toString(opacity));
        props.setProperty("scale", Integer.toString(scale));
        props.setProperty("anim", Boolean.toString(animations));
        props.setProperty("animSpeed", Integer.toString(animSpeed));
        File file = file();
        try {
            file.getParentFile().mkdirs();
            try (OutputStream out = new FileOutputStream(file)) {
                props.store(out, "Voltex HUD");
            }
        } catch (IOException ignored) {
            // Settings are a convenience; a failed write must never crash the game.
        }
    }

    private static boolean bool(Properties p, String key, boolean def) {
        return Boolean.parseBoolean(p.getProperty(key, Boolean.toString(def)));
    }

    private static float num(Properties p, String key, float def) {
        try {
            return Float.parseFloat(p.getProperty(key, Float.toString(def)));
        } catch (NumberFormatException e) {
            return def;
        }
    }

    private static int intOf(Properties p, String key, int def) {
        try {
            return Integer.parseInt(p.getProperty(key, Integer.toString(def)));
        } catch (NumberFormatException e) {
            return def;
        }
    }

    static int clampInt(int v, int min, int max) {
        return Math.max(min, Math.min(max, v));
    }

    static float clampF(float v) {
        return Math.max(0f, Math.min(1f, v));
    }
}
