package app.voltex.hud;

import net.minecraft.client.gui.GuiScreen;
import net.minecraft.client.renderer.GlStateManager;
import org.lwjgl.input.Keyboard;

import java.io.IOException;

/** Full-screen editor: drag the HUD elements to where you want them. */
public final class HudEditorGui extends GuiScreen {
    private final GuiScreen parent;
    private int dragging = -1;
    private float grabX;
    private float grabY;

    public HudEditorGui(GuiScreen parent) {
        this.parent = parent;
    }

    private float scale() {
        return HudConfig.get().scale / 100f;
    }

    @Override
    public boolean doesGuiPauseGame() {
        return false;
    }

    @Override
    public void drawScreen(int mx, int my, float partialTicks) {
        Ui.beginFrame();
        HudConfig cfg = HudConfig.get();
        float s = scale();
        int accent = Theme.accent();

        Ui.rect(0, 0, width, height, 0x88000000);
        Ui.textCentered(fontRendererObj, "Drag the HUD elements. Esc to go back.", width / 2, 8,
                Theme.text(), true);

        float uw = width / s;
        float uh = height / s;
        GlStateManager.pushMatrix();
        GlStateManager.scale(s, s, 1f);
        for (HudElement element : HudElement.values()) {
            int i = element.ordinal();
            if (!cfg.visible[i]) {
                continue;
            }
            int[] p = HudElement.place(element, Math.round(uw), Math.round(uh), fontRendererObj);
            int w = element.width(fontRendererObj);
            int h = element.height(fontRendererObj);
            element.draw(fontRendererObj, p[0], p[1]);
            Ui.outline(p[0] - 1, p[1] - 1, w + 2, h + 2, accent);
        }
        GlStateManager.popMatrix();
    }

    @Override
    protected void mouseClicked(int mx, int my, int button) throws IOException {
        if (button != 0) {
            return;
        }
        HudConfig cfg = HudConfig.get();
        float s = scale();
        float ux = mx / s;
        float uy = my / s;
        int uw = Math.round(width / s);
        int uh = Math.round(height / s);
        for (HudElement element : HudElement.values()) {
            int i = element.ordinal();
            if (!cfg.visible[i]) {
                continue;
            }
            int[] p = HudElement.place(element, uw, uh, fontRendererObj);
            int w = element.width(fontRendererObj);
            int h = element.height(fontRendererObj);
            if (ux >= p[0] && ux < p[0] + w && uy >= p[1] && uy < p[1] + h) {
                dragging = i;
                grabX = ux - p[0];
                grabY = uy - p[1];
                return;
            }
        }
    }

    @Override
    protected void mouseClickMove(int mx, int my, int button, long timeSinceLastClick) {
        if (dragging < 0) {
            return;
        }
        HudConfig cfg = HudConfig.get();
        float s = scale();
        int uw = Math.round(width / s);
        int uh = Math.round(height / s);
        HudElement element = HudElement.values()[dragging];
        int maxX = Math.max(0, uw - element.width(fontRendererObj));
        int maxY = Math.max(0, uh - element.height(fontRendererObj));
        float x = mx / s - grabX;
        float y = my / s - grabY;
        cfg.posX[dragging] = maxX == 0 ? 0f : HudConfig.clampF(x / maxX);
        cfg.posY[dragging] = maxY == 0 ? 0f : HudConfig.clampF(y / maxY);
    }

    @Override
    protected void mouseReleased(int mx, int my, int state) {
        if (dragging >= 0) {
            dragging = -1;
            HudConfig.get().save();
        }
    }

    @Override
    protected void keyTyped(char typedChar, int keyCode) throws IOException {
        if (keyCode == 1 || keyCode == Keyboard.KEY_RSHIFT) {
            mc.displayGuiScreen(parent);
        }
    }

    @Override
    public void onGuiClosed() {
        HudConfig.get().save();
    }
}
