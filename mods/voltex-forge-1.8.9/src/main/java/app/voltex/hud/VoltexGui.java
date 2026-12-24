package app.voltex.hud;

import net.minecraft.client.gui.GuiButton;
import net.minecraft.client.gui.GuiScreen;

import java.io.IOException;

/** Opened with Right Shift. Toggles the HUD parts and picks its corner. */
public final class VoltexGui extends GuiScreen {
    private static final int W = 200;
    private static final int H = 20;
    private static final int GAP = 6;

    private static final int ID_FPS = 1;
    private static final int ID_CPS = 2;
    private static final int ID_WASD = 3;
    private static final int ID_CORNER = 4;
    private static final int ID_DONE = 5;

    @Override
    public void initGui() {
        this.buttonList.clear();
        HudConfig config = HudConfig.get();
        int x = this.width / 2 - W / 2;
        int y = this.height / 2 - 60;
        this.buttonList.add(new GuiButton(ID_FPS, x, y, W, H, toggleText("FPS", config.showFps)));
        this.buttonList.add(new GuiButton(ID_CPS, x, y + (H + GAP), W, H, toggleText("CPS", config.showCps)));
        this.buttonList.add(new GuiButton(ID_WASD, x, y + 2 * (H + GAP), W, H, toggleText("WASD", config.showWasd)));
        this.buttonList.add(new GuiButton(ID_CORNER, x, y + 3 * (H + GAP), W, H, cornerText(config)));
        this.buttonList.add(new GuiButton(ID_DONE, x, y + 4 * (H + GAP) + 6, W, H, "Done"));
    }

    @Override
    protected void actionPerformed(GuiButton button) throws IOException {
        HudConfig config = HudConfig.get();
        switch (button.id) {
            case ID_FPS:
                config.showFps = !config.showFps;
                button.displayString = toggleText("FPS", config.showFps);
                break;
            case ID_CPS:
                config.showCps = !config.showCps;
                button.displayString = toggleText("CPS", config.showCps);
                break;
            case ID_WASD:
                config.showWasd = !config.showWasd;
                button.displayString = toggleText("WASD", config.showWasd);
                break;
            case ID_CORNER:
                config.corner = (config.corner + 1) % HudConfig.CORNERS.length;
                button.displayString = cornerText(config);
                break;
            case ID_DONE:
                this.mc.displayGuiScreen(null);
                break;
            default:
                break;
        }
    }

    @Override
    public void drawScreen(int mouseX, int mouseY, float partialTicks) {
        drawDefaultBackground();
        drawCenteredString(this.fontRendererObj, "Voltex HUD", this.width / 2, this.height / 2 - 84, 0xFFFFFF);
        super.drawScreen(mouseX, mouseY, partialTicks);
    }

    @Override
    public void onGuiClosed() {
        HudConfig.get().save();
    }

    @Override
    public boolean doesGuiPauseGame() {
        return false;
    }

    private static String toggleText(String label, boolean on) {
        return label + ": " + (on ? "ON" : "OFF");
    }

    private static String cornerText(HudConfig config) {
        return "Corner: " + HudConfig.CORNERS[config.corner];
    }
}
