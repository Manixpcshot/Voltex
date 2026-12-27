package app.voltex.hud;

import net.minecraft.client.gui.GuiControls;
import net.minecraft.client.gui.GuiLanguage;
import net.minecraft.client.gui.GuiResourcePacks;
import net.minecraft.client.gui.GuiScreen;
import net.minecraft.client.gui.GuiScreenOptionsSounds;
import net.minecraft.client.gui.GuiVideoSettings;
import org.lwjgl.input.Keyboard;

import java.io.IOException;
import java.util.ArrayList;
import java.util.List;

/**
 * Voltex Options. A tile grid over the vanilla option screens: each tile opens
 * the original screen, so nothing is lost. The Voltex HUD tile is added too.
 */
public final class VoltexOptionsScreen extends GuiScreen {
    private static final int PANEL_W = 420;
    private static final int TILE_H = 46;
    private static final int GAP = 8;

    private final GuiScreen parent;
    private final List<Tile> tiles = new ArrayList<Tile>();
    private int mouseX;
    private int mouseY;

    private static final class Tile {
        final String title;
        final String hint;
        final Runnable action;
        int x;
        int y;
        int w;

        Tile(String title, String hint, Runnable action) {
            this.title = title;
            this.hint = hint;
            this.action = action;
        }
    }

    public VoltexOptionsScreen(GuiScreen parent) {
        this.parent = parent;
        Ui.restart("options.open");
    }

    @Override
    public boolean doesGuiPauseGame() {
        return false;
    }

    @Override
    public void initGui() {
        tiles.clear();
        tiles.add(new Tile("Video", "Graphics, render distance, FPS cap",
                () -> mc.displayGuiScreen(new GuiVideoSettings(this, mc.gameSettings))));
        tiles.add(new Tile("Controls", "Keys, mouse and sensitivity",
                () -> mc.displayGuiScreen(new GuiControls(this, mc.gameSettings))));
        tiles.add(new Tile("Music & sounds", "Volume for every sound source",
                () -> mc.displayGuiScreen(new GuiScreenOptionsSounds(this, mc.gameSettings))));
        tiles.add(new Tile("Resource packs", "Textures and pack order",
                () -> mc.displayGuiScreen(new GuiResourcePacks(this))));
        tiles.add(new Tile("Language", "Interface language",
                () -> mc.displayGuiScreen(new GuiLanguage(this, mc.gameSettings, mc.getLanguageManager()))));
        tiles.add(new Tile("Voltex HUD", "Modules, layout, theme and performance",
                () -> mc.displayGuiScreen(new VoltexGui(this))));
    }

    @Override
    public void drawScreen(int mx, int my, float partialTicks) {
        this.mouseX = mx;
        this.mouseY = my;
        Ui.beginFrame();
        int accent = Theme.accent();
        int secondary = Theme.secondary();
        float open = Ui.reveal("options.open", 260);

        Ui.gradient(0, 0, width, height, Ui.fade(0x66000000, open), Ui.fade(0xB3000000, open));
        int pw = Math.min(PANEL_W, width - 24);
        int cols = 2;
        int rows = (tiles.size() + cols - 1) / cols;
        int bodyH = rows * (TILE_H + GAP) - GAP;
        int ph = Math.min(height - 24, 70 + bodyH + 58);
        int px = (width - pw) / 2;
        int py = (height - ph) / 2 + Math.round((1f - open) * 16f);

        Ui.halo(px, py, pw, ph, accent, open);
        Ui.glass(px, py, pw, ph, Theme.panel(), 0.95f, open);
        Ui.hgradient(px, py, pw, 2, Ui.fade(accent, open), Ui.fade(secondary, open));

        Ui.brandMark(px + 18, py + 18, 30, accent, open);
        Ui.title(fontRendererObj, "Options", px + 60, py + 16, Ui.fade(Theme.text(), open), 1.3f);
        Ui.text(fontRendererObj, "Game settings, controls and the Voltex suite", px + 60, py + 36,
                Ui.fade(Theme.muted(), open), false);
        Ui.rect(px + 18, py + 58, pw - 36, 1, Ui.fade(0x22FFFFFF, open));

        int tw = (pw - 36 - GAP) / cols;
        int startY = py + 68;
        for (int i = 0; i < tiles.size(); i++) {
            Tile tile = tiles.get(i);
            tile.x = px + 18 + (i % cols) * (tw + GAP);
            tile.y = startY + (i / cols) * (TILE_H + GAP);
            tile.w = tw;
            drawTile(tile, i, accent, secondary, open);
        }

        // Done button, bottom right.
        int bw = 96;
        int bx = px + pw - 18 - bw;
        int by = py + ph - 44;
        boolean hov = hover(bx, by, bw, 28);
        float hv = Ui.animate("options.done", hov ? 1f : 0f);
        Ui.surface(bx, by, bw, 28, Ui.mix(accent, 0xFFFFFFFF, 0.1f * hv), 0.96f, open);
        Ui.textCentered(fontRendererObj, "Done", bx + bw / 2, by + 10, Ui.fade(Theme.panel(), open), false);
    }

    private void drawTile(Tile tile, int index, int accent, int secondary, float open) {
        float hv = Ui.animate("tile." + index, hover(tile.x, tile.y, tile.w, TILE_H) ? 1f : 0f);
        Ui.surface(tile.x, tile.y, tile.w, TILE_H, Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.04f + 0.06f * hv), 0.9f, open);
        // Accent strip grows in on hover, with a soft gradient.
        int stripH = Math.round(TILE_H * (0.3f + 0.4f * hv));
        Ui.gradient(tile.x, tile.y + (TILE_H - stripH) / 2, 3, stripH,
                Ui.fade(secondary, open), Ui.fade(accent, open));
        Ui.text(fontRendererObj, tile.title, tile.x + 14, tile.y + 9,
                Ui.fade(Theme.text(), open), false);
        Ui.text(fontRendererObj, tile.hint, tile.x + 14, tile.y + 25,
                Ui.fade(Theme.muted(), open), false);
        Ui.text(fontRendererObj, "›", tile.x + tile.w - 14, tile.y + (TILE_H - 8) / 2,
                Ui.fade(Ui.mix(Theme.muted(), accent, hv), open), false);
    }

    private boolean hover(int x, int y, int w, int h) {
        return mouseX >= x && mouseX < x + w && mouseY >= y && mouseY < y + h;
    }

    @Override
    protected void mouseClicked(int mx, int my, int button) throws IOException {
        if (button != 0) {
            return;
        }
        for (Tile tile : tiles) {
            if (hover(tile.x, tile.y, tile.w, TILE_H)) {
                tile.action.run();
                return;
            }
        }
        if (hoverDone()) {
            mc.displayGuiScreen(parent);
        }
    }

    /** The Done button sits in the panel's bottom-right corner; these numbers match drawScreen. */
    private boolean hoverDone() {
        int pw = Math.min(PANEL_W, width - 24);
        int rows = (tiles.size() + 1) / 2;
        int bodyH = rows * (TILE_H + GAP) - GAP;
        int ph = Math.min(height - 24, 70 + bodyH + 58);
        int px = (width - pw) / 2;
        int py = (height - ph) / 2;
        return hover(px + pw - 18 - 96, py + ph - 44, 96, 28);
    }

    @Override
    protected void keyTyped(char typedChar, int keyCode) throws IOException {
        if (keyCode == Keyboard.KEY_ESCAPE) {
            mc.displayGuiScreen(parent);
        }
    }
}
