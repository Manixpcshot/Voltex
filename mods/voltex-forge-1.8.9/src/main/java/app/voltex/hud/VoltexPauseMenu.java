package app.voltex.hud;

import net.minecraft.client.gui.GuiMultiplayer;
import net.minecraft.client.gui.GuiScreen;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.client.multiplayer.WorldClient;
import org.lwjgl.input.Keyboard;

import java.io.IOException;
import java.util.ArrayList;
import java.util.List;

/**
 * Voltex pause menu (Esc in game). It replaces the vanilla pause screen with the
 * same look as the title screen: a glass side panel over the dimmed world.
 */
public final class VoltexPauseMenu extends GuiScreen {
    private static final int PANEL_W = 250;
    private static final int BTN_H = 30;
    private static final int BTN_GAP = 6;

    private final List<Item> items = new ArrayList<Item>();
    private int mouseX;
    private int mouseY;

    private static final class Item {
        final String label;
        final Runnable action;
        final boolean primary;
        final boolean danger;
        int x;
        int y;

        Item(String label, Runnable action, boolean primary, boolean danger) {
            this.label = label;
            this.action = action;
            this.primary = primary;
            this.danger = danger;
        }
    }

    public VoltexPauseMenu() {
        // Start closed so the panel slides in each time the menu opens.
        Ui.restart("pause.open");
    }

    @Override
    public void initGui() {
        items.clear();
        items.add(new Item("Back to game", this::resume, true, false));
        items.add(new Item("Voltex Menu", () -> mc.displayGuiScreen(new VoltexGui(this)), false, false));
        items.add(new Item("Options", () -> mc.displayGuiScreen(new VoltexOptionsScreen(this)), false, false));
        items.add(new Item("Quit to title", this::quitToTitle, false, true));
    }

    private void resume() {
        mc.displayGuiScreen(null);
        mc.setIngameFocus();
    }

    /** Leaves the world the same way the vanilla pause menu does. */
    private void quitToTitle() {
        boolean integrated = mc.isIntegratedServerRunning();
        if (mc.theWorld != null) {
            mc.theWorld.sendQuittingDisconnectingPacket();
        }
        mc.loadWorld((WorldClient) null);
        if (integrated) {
            mc.displayGuiScreen(new VoltexMainMenu());
        } else {
            mc.displayGuiScreen(new GuiMultiplayer(new VoltexMainMenu()));
        }
    }

    @Override
    public void drawScreen(int mx, int my, float partialTicks) {
        this.mouseX = mx;
        this.mouseY = my;
        Ui.beginFrame();
        int accent = Theme.accent();
        float open = Ui.reveal("pause.open", 260);

        // Dim the world behind the menu, and slide the panel in from the left.
        Ui.gradient(0, 0, width, height, Ui.fade(0x88000000, open), Ui.fade(0xB3000000, open));
        int ph = Math.min(height - 24, 250);
        int pw = PANEL_W;
        int px = 16 - Math.round((1f - open) * 24f);
        int py = (height - ph) / 2;
        Ui.halo(px, py, pw, ph, accent, open);
        Ui.glass(px, py, pw, ph, Theme.panel(), 0.94f, open);
        Ui.hgradient(px, py, pw, 2, Ui.fade(accent, open), Ui.fade(Theme.secondary(), open));

        Ui.brandMark(px + 16, py + 18, 28, accent, open);
        Ui.title(fontRendererObj, "PAUSED", px + 52, py + 16, Ui.fade(Theme.text(), open), 1.15f);
        Ui.text(fontRendererObj, serverName(), px + 52, py + 30, Ui.fade(Theme.muted(), open), false);
        Ui.rect(px + 16, py + 56, pw - 32, 1, Ui.fade(0x22FFFFFF, open));

        int by = py + 68;
        for (int i = 0; i < items.size(); i++) {
            Item item = items.get(i);
            item.x = px + 16;
            item.y = by + i * (BTN_H + BTN_GAP);
            drawItem(item, i, accent, open);
        }
        Ui.text(fontRendererObj, "Esc returns to the game", px + 16, py + ph - 18,
                Ui.fade(Theme.muted(), open), false);
    }

    private String serverName() {
        if (mc.isIntegratedServerRunning()) {
            return "Singleplayer";
        }
        ServerData data = mc.getCurrentServerData();
        return data != null && data.serverName != null ? data.serverName : "Multiplayer";
    }

    private void drawItem(Item item, int index, int accent, float open) {
        int w = PANEL_W - 32;
        float hv = Ui.animate("pm.hover" + index, hover(item.x, item.y, w, BTN_H) ? 1f : 0f);
        int fill;
        if (item.primary) {
            fill = Ui.mix(accent, 0xFFFFFFFF, 0.1f * hv);
        } else if (item.danger) {
            fill = Ui.mix(0xFFF87171, 0xFF000000, 0.6f + 0.1f * (1f - hv));
        } else {
            fill = Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.07f + 0.1f * hv);
        }
        if (item.primary) {
            Ui.hgradient(item.x, item.y, w, BTN_H, Ui.fade(fill, open), Ui.fade(Theme.secondary(), open));
        } else {
            Ui.surface(item.x, item.y, w, BTN_H, fill, 0.86f, open);
        }
        Ui.text(fontRendererObj, item.label, item.x + 14, item.y + (BTN_H - 8) / 2,
                Ui.fade(item.danger ? 0xFFFCA5A5 : Theme.text(), open), false);
    }

    private boolean hover(int x, int y, int w, int h) {
        return mouseX >= x && mouseX < x + w && mouseY >= y && mouseY < y + h;
    }

    @Override
    protected void mouseClicked(int mx, int my, int button) throws IOException {
        if (button != 0) {
            return;
        }
        for (Item item : items) {
            if (hover(item.x, item.y, PANEL_W - 32, BTN_H)) {
                item.action.run();
                return;
            }
        }
    }

    @Override
    protected void keyTyped(char typedChar, int keyCode) throws IOException {
        if (keyCode == Keyboard.KEY_ESCAPE) {
            resume();
        } else if (keyCode == VoltexHudMod.openKeyCode()) {
            mc.displayGuiScreen(new VoltexGui(this));
        }
    }
}
