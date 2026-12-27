package app.voltex.hud;

import net.minecraft.client.Minecraft;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.Properties;

/** All Voltex HUD options, stored in config/voltex-hud.properties and in preset slots. */
public final class HudConfig {
    public static final int OPACITY_MIN = 20;
    public static final int OPACITY_MAX = 100;
    public static final int SCALE_MIN = 50;
    public static final int SCALE_MAX = 150;
    public static final int SPEED_MIN = 1;
    public static final int SPEED_MAX = 10;
    public static final int PRESET_SLOTS = 3;
    public static final int ELEMENT_SCALE_MIN = 50;
    public static final int ELEMENT_SCALE_MAX = 200;

    private static final HudConfig INSTANCE = new HudConfig();

    /** Per element, indexed by HudElement ordinal. */
    public final boolean[] visible = HudElement.DEFAULT_VISIBLE.clone();
    /** Top-left corner as a fraction of the free space on screen (0..1). */
    public final float[] posX = new float[HudElement.values().length];
    public final float[] posY = new float[HudElement.values().length];
    /** Shortcut key that shows or hides each element. 0 means no key. */
    public final int[] keys = new int[HudElement.values().length];
    /** Per-element size in percent (ELEMENT_SCALE_MIN..MAX). */
    public final int[] scales = new int[HudElement.values().length];

    public boolean background = true;
    public boolean shadow = true;
    public int theme = 0;
    public int opacity = 75;
    public int scale = 100;
    public boolean animations = true;
    public int animSpeed = 5;
    /** Graphics quality: Ui.QUALITY_LOW, BALANCED or HIGH. Lower means fewer draw calls. */
    public int quality = Ui.QUALITY_BALANCED;
    /** Solid panels instead of glass: one flat rectangle per panel. */
    public boolean solid = false;
    /** Show the word "FPS" next to the number. */
    public boolean fpsLabel = true;
    /** Colour the FPS number by value: green, yellow, red. */
    public boolean fpsColor = true;
    /** Replace the vanilla title and pause screens with the Voltex ones. */
    public boolean customMenus = true;

    private HudConfig() {
        resetLayout();
    }

    public static HudConfig get() {
        return INSTANCE;
    }

    private static File configDir() {
        return new File(Minecraft.getMinecraft().mcDataDir, "config");
    }

    /** File that holds preset slot {@code slot} (1..PRESET_SLOTS). */
    public static File slotFile(int slot) {
        return new File(configDir(), "voltex-hud-slot" + slot + ".properties");
    }

    /** Puts every element back in its default place and visibility. Keys are kept. */
    public void resetLayout() {
        for (HudElement element : HudElement.values()) {
            int i = element.ordinal();
            visible[i] = HudElement.DEFAULT_VISIBLE[i];
            posX[i] = 0.01f + 0.2f * (i / 4);
            posY[i] = 0.01f + 0.06f * (i % 4);
            scales[i] = 100;
        }
    }

    /** Loads the main config at startup. Missing or broken values keep their defaults. */
    public static void load() {
        INSTANCE.loadFrom(new File(configDir(), "voltex-hud.properties"));
    }

    /** Reads a config file into this instance. Returns false when the file is missing. */
    public boolean loadFrom(File source) {
        if (!source.isFile()) {
            return false;
        }
        Properties props = new Properties();
        try (InputStream in = new FileInputStream(source)) {
            props.load(in);
        } catch (IOException ignored) {
            return false;
        }
        apply(props);
        return true;
    }

    /** Writes the main config. Called on every change, so a crash loses nothing. */
    public void save() {
        saveTo(new File(configDir(), "voltex-hud.properties"));
    }

    public void saveTo(File target) {
        Properties props = toProperties();
        try {
            File parent = target.getParentFile();
            if (parent != null) {
                parent.mkdirs();
            }
            try (OutputStream out = new FileOutputStream(target)) {
                props.store(out, "Voltex HUD");
            }
        } catch (IOException ignored) {
            // Settings are a convenience; a failed write must never crash the game.
        }
    }

    private void apply(Properties props) {
        for (HudElement element : HudElement.values()) {
            int i = element.ordinal();
            String key = element.key();
            visible[i] = bool(props, key, visible[i]);
            posX[i] = clampF(num(props, key + ".x", posX[i]));
            posY[i] = clampF(num(props, key + ".y", posY[i]));
            keys[i] = clampInt(intOf(props, key + ".key", keys[i]), 0, 255);
            scales[i] = clampInt(intOf(props, key + ".scale", scales[i]), ELEMENT_SCALE_MIN, ELEMENT_SCALE_MAX);
        }
        background = bool(props, "bg", background);
        shadow = bool(props, "shadow", shadow);
        theme = clampInt(intOf(props, "theme", theme), 0, Theme.NAMES.length - 1);
        opacity = clampInt(intOf(props, "opacity", opacity), OPACITY_MIN, OPACITY_MAX);
        scale = clampInt(intOf(props, "scale", scale), SCALE_MIN, SCALE_MAX);
        animations = bool(props, "anim", animations);
        animSpeed = clampInt(intOf(props, "animSpeed", animSpeed), SPEED_MIN, SPEED_MAX);
        quality = clampInt(intOf(props, "quality", quality), Ui.QUALITY_LOW, Ui.QUALITY_HIGH);
        solid = bool(props, "solid", solid);
        fpsLabel = bool(props, "fps.label", fpsLabel);
        fpsColor = bool(props, "fps.color", fpsColor);
        customMenus = bool(props, "menus", customMenus);
    }

    private Properties toProperties() {
        Properties props = new Properties();
        for (HudElement element : HudElement.values()) {
            int i = element.ordinal();
            String key = element.key();
            props.setProperty(key, Boolean.toString(visible[i]));
            props.setProperty(key + ".x", Float.toString(posX[i]));
            props.setProperty(key + ".y", Float.toString(posY[i]));
            props.setProperty(key + ".key", Integer.toString(keys[i]));
            props.setProperty(key + ".scale", Integer.toString(scales[i]));
        }
        props.setProperty("bg", Boolean.toString(background));
        props.setProperty("shadow", Boolean.toString(shadow));
        props.setProperty("theme", Integer.toString(theme));
        props.setProperty("opacity", Integer.toString(opacity));
        props.setProperty("scale", Integer.toString(scale));
        props.setProperty("anim", Boolean.toString(animations));
        props.setProperty("animSpeed", Integer.toString(animSpeed));
        props.setProperty("quality", Integer.toString(quality));
        props.setProperty("solid", Boolean.toString(solid));
        props.setProperty("fps.label", Boolean.toString(fpsLabel));
        props.setProperty("fps.color", Boolean.toString(fpsColor));
        props.setProperty("menus", Boolean.toString(customMenus));
        return props;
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
        if (Float.isNaN(v)) {
            return 0f;
        }
        return Math.max(0f, Math.min(1f, v));
    }
}
