package app.voltex.hud;

import net.minecraft.client.Minecraft;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.Properties;

/** HUD options, stored in config/voltex-hud.properties. */
public final class HudConfig {
    /** Corner order used by the settings button. */
    public static final String[] CORNERS = {"top-left", "top-right", "bottom-left", "bottom-right"};

    private static final HudConfig INSTANCE = new HudConfig();

    public boolean showFps = true;
    public boolean showCps = true;
    public boolean showWasd = true;
    public int corner = 0;

    private HudConfig() {
    }

    public static HudConfig get() {
        return INSTANCE;
    }

    private static File file() {
        return new File(new File(Minecraft.getMinecraft().mcDataDir, "config"), "voltex-hud.properties");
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
        INSTANCE.showFps = Boolean.parseBoolean(props.getProperty("fps", "true"));
        INSTANCE.showCps = Boolean.parseBoolean(props.getProperty("cps", "true"));
        INSTANCE.showWasd = Boolean.parseBoolean(props.getProperty("wasd", "true"));
        try {
            INSTANCE.corner = Math.floorMod(Integer.parseInt(props.getProperty("corner", "0")), CORNERS.length);
        } catch (NumberFormatException ignored) {
            INSTANCE.corner = 0;
        }
    }

    public void save() {
        Properties props = new Properties();
        props.setProperty("fps", Boolean.toString(showFps));
        props.setProperty("cps", Boolean.toString(showCps));
        props.setProperty("wasd", Boolean.toString(showWasd));
        props.setProperty("corner", Integer.toString(corner));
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
}
