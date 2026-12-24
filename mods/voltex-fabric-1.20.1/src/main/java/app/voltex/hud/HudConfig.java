package app.voltex.hud;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Properties;

import net.fabricmc.loader.api.FabricLoader;

/** HUD options, stored in config/voltex-hud.properties. */
public final class HudConfig {
    /** Corner order used by the settings button: top-left, top-right, bottom-left, bottom-right. */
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

    private static Path file() {
        return FabricLoader.getInstance().getConfigDir().resolve("voltex-hud.properties");
    }

    public static void load() {
        Path path = file();
        if (!Files.isRegularFile(path)) {
            return;
        }
        Properties props = new Properties();
        try (InputStream in = Files.newInputStream(path)) {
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
        Path path = file();
        try {
            Files.createDirectories(path.getParent());
            try (OutputStream out = Files.newOutputStream(path)) {
                props.store(out, "Voltex HUD");
            }
        } catch (IOException ignored) {
            // Settings are a convenience; a failed write must never crash the game.
        }
    }
}
