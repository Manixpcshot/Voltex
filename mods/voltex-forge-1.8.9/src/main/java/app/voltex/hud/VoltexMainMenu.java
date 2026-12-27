package app.voltex.hud;

import net.minecraft.client.gui.GuiMultiplayer;
import net.minecraft.client.gui.GuiOptions;
import net.minecraft.client.gui.GuiScreen;
import net.minecraft.client.gui.GuiSelectWorld;
import net.minecraft.client.renderer.GlStateManager;

import java.io.IOException;
import java.util.ArrayList;
import java.util.List;

/**
 * Voltex title screen. It replaces the vanilla main menu: a dark field with
 * soft accent glows, the wordmark, and a stack of glass buttons. The vanilla
 * entries (singleplayer, multiplayer, options, quit) are all kept.
 */
public final class VoltexMainMenu extends GuiScreen {
    private static final int BTN_W = 230;
    private static final int BTN_H = 30;
    private static final int BTN_GAP = 6;

    private final List<Item> items = new ArrayList<Item>();
    private int mouseX;
    private int mouseY;

    /** One button: a label, a click action and a flag for the primary style. */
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

    @Override
    public boolean doesGuiPauseGame() {
        return false;
    }

    @Override
    public void initGui() {
        items.clear();
        items.add(new Item("Singleplayer", () -> mc.displayGuiScreen(new GuiSelectWorld(this)), false, false));
        items.add(new Item("Multiplayer", () -> mc.displayGuiScreen(new GuiMultiplayer(this)), false, false));
        items.add(new Item("Voltex Menu", () -> mc.displayGuiScreen(new VoltexGui(this)), true, false));
        items.add(new Item("Options", () -> mc.displayGuiScreen(new GuiOptions(this, mc.gameSettings)), false, false));
        items.add(new Item("Quit", () -> mc.shutdown(), false, true));
    }

    @Override
    public void drawScreen(int mx, int my, float partialTicks) {
        this.mouseX = mx;
        this.mouseY = my;
        Ui.beginFrame();
        int accent = Theme.accent();
        int panel = Theme.panel();

        // Background: a dark gradient with two accent glows and a faint grid on High quality.
        Ui.gradient(0, 0, width, height, Ui.mix(panel, 0xFF000000, 0.35f), Ui.mix(panel, 0xFF000000, 0.8f));
        Ui.glow(width / 4, height / 3, Math.max(120, height / 2), accent, 1f);
        Ui.glow(width * 4 / 5, height * 4 / 5, Math.max(90, height / 3), Ui.mix(accent, 0xFF22D3EE, 0.5f), 1f);
        if (Ui.quality() == Ui.QUALITY_HIGH) {
            for (int y = 0; y < height; y += 24) {
                Ui.rect(0, y, width, 1, 0x08FFFFFF);
            }
        }

        // Wordmark block, left aligned, on a fixed column.
        int left = Math.max(28, width / 10);
        int top = Math.max(24, height / 5);
        Ui.brandMark(left, top, 36, accent, 1f);
        GlStateManager.pushMatrix();
        GlStateManager.translate(left + 48, top + 2, 0f);
        GlStateManager.scale(2.2f, 2.2f, 1f);
        fontRendererObj.drawStringWithShadow("VOLTEX", 0, 0, Theme.text());
        GlStateManager.popMatrix();
        Ui.rect(left + 48, top + 32, 64, 2, accent);
        Ui.text(fontRendererObj, "Forge 1.8.9 · HUD, menu and layout suite", left + 48, top + 40,
                Theme.muted(), false);

        // Button stack.
        int by = top + 70;
        for (int i = 0; i < items.size(); i++) {
            Item item = items.get(i);
            item.x = left;
            item.y = by + i * (BTN_H + BTN_GAP);
            drawItem(item, i, accent);
        }

        // Footer: version on the left, a hint on the right.
        Ui.text(fontRendererObj, "Voltex HUD v" + VoltexHudMod.VERSION, left, height - 16,
                Ui.fade(Theme.muted(), 0.9f), false);
        String hint = "Right Shift opens the Voltex menu in game";
        Ui.text(fontRendererObj, hint, width - 12 - fontRendererObj.getStringWidth(hint), height - 16,
                Ui.fade(Theme.muted(), 0.9f), false);
    }

    private void drawItem(Item item, int index, int accent) {
        float hv = Ui.animate("mm.hover" + index, hover(item.x, item.y, BTN_W, BTN_H) ? 1f : 0f);
        int fill;
        if (item.primary) {
            fill = Ui.mix(accent, 0xFFFFFFFF, 0.1f * hv);
        } else if (item.danger) {
            fill = Ui.mix(0xFFF87171, 0xFF000000, 0.55f + 0.15f * (1f - hv));
        } else {
            fill = Ui.mix(Theme.panel(), 0xFFFFFFFF, 0.07f + 0.1f * hv);
        }
        Ui.surface(item.x, item.y, BTN_W, BTN_H, fill, item.primary ? 0.96f : 0.86f, 1f);
        // A bar on the left grows in on hover, a quiet cue that the button is live.
        int barH = Math.round(BTN_H * 0.6f * hv);
        if (barH > 0) {
            Ui.rect(item.x, item.y + (BTN_H - barH) / 2, 3, barH, Ui.fade(item.danger ? 0xFFF87171 : accent, 1f));
        }
        Ui.text(fontRendererObj, item.label, item.x + 16, item.y + (BTN_H - 8) / 2,
                item.danger ? 0xFFFCA5A5 : Theme.text(), false);
        if (item.primary) {
            Ui.text(fontRendererObj, "›", item.x + BTN_W - 14, item.y + (BTN_H - 8) / 2, Ui.fade(Theme.text(), 0.8f), false);
        }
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
            if (hover(item.x, item.y, BTN_W, BTN_H)) {
                item.action.run();
                return;
            }
        }
    }

    @Override
    protected void keyTyped(char typedChar, int keyCode) throws IOException {
        // Right Shift opens the Voltex menu from here too, like in game.
        if (keyCode == org.lwjgl.input.Keyboard.KEY_RSHIFT) {
            mc.displayGuiScreen(new VoltexGui(this));
        }
    }
}
