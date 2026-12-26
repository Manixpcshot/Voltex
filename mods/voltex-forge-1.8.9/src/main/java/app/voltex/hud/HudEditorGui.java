package app.voltex.hud;

import net.minecraft.client.gui.GuiScreen;
import net.minecraft.client.renderer.GlStateManager;
import org.lwjgl.input.Keyboard;
import org.lwjgl.input.Mouse;

import java.io.IOException;

/**
 * Layout editor. Drag any HUD element to move it. Edges and the centre snap, and
 * guides show while you drag. The wheel changes an element's size, right-click
 * resets it, and the arrow keys nudge the selected one (Shift for bigger steps).
 */
public final class HudEditorGui extends GuiScreen {
    private static final int SNAP = 6;
    private static final int BAR_H = 28;
    private static final int BUTTON_W = 74;
    private static final int WHEEL_STEP = 5;

    private final GuiScreen parent;
    private int selected = -1;
    private int dragging = -1;
    private float grabX;
    private float grabY;
    private boolean guideX;
    private boolean guideY;
    private int mouseX;
    private int mouseY;
    private int[] doneButton = new int[4];
    private int[] resetButton = new int[4];

    public HudEditorGui(GuiScreen parent) {
        this.parent = parent;
    }

    @Override
    public boolean doesGuiPauseGame() {
        return false;
    }

    private float globalScale() {
        return HudConfig.get().scale / 100f;
    }

    private int unscaledW() {
        return Math.round(width / globalScale());
    }

    private int unscaledH() {
        return Math.round(height / globalScale());
    }

    /** Current box of element i in unscaled coordinates: {x, y, w, h}. */
    private int[] box(int i) {
        HudElement element = HudElement.values()[i];
        int[] p = HudElement.place(element, unscaledW(), unscaledH(), fontRendererObj);
        return new int[]{p[0], p[1], element.scaledWidth(fontRendererObj), element.scaledHeight(fontRendererObj)};
    }

    private int hitElement(float ux, float uy) {
        HudConfig cfg = HudConfig.get();
        HudElement[] all = HudElement.values();
        for (int i = all.length - 1; i >= 0; i--) {
            if (!cfg.visible[i]) {
                continue;
            }
            int[] b = box(i);
            if (ux >= b[0] && ux < b[0] + b[2] && uy >= b[1] && uy < b[1] + b[3]) {
                return i;
            }
        }
        return -1;
    }

    @Override
    public void drawScreen(int mx, int my, float partialTicks) {
        this.mouseX = mx;
        this.mouseY = my;
        Ui.beginFrame();
        HudConfig cfg = HudConfig.get();
        int accent = Theme.accent();
        float s = globalScale();

        // Dim the world with a soft vertical gradient.
        Ui.gradient(0, 0, width, height, 0x88050510, 0xCC05050F);

        // Top bar: instructions on the left, buttons on the right.
        int barW = Math.min(620, width - 16);
        int barX = (width - barW) / 2;
        Ui.glass(barX, 6, barW, BAR_H, Theme.panel(), 0.9f, 1f);
        Ui.text(fontRendererObj,
                "Drag to move · Wheel to resize · Right-click resets · Arrows nudge",
                barX + 10, 6 + (BAR_H - 8) / 2, Ui.fade(Theme.text(), 1f), false);
        int doneX = barX + barW - BUTTON_W - 6;
        int resetX = doneX - BUTTON_W - 6;
        resetButton = new int[]{resetX, 11, BUTTON_W, 18};
        doneButton = new int[]{doneX, 11, BUTTON_W, 18};
        drawBarButton(resetButton, "Reset all", false);
        drawBarButton(doneButton, "Done", true);

        // Elements are drawn at the global scale, in unscaled coordinates.
        GlStateManager.pushMatrix();
        GlStateManager.scale(s, s, 1f);
        int uw = unscaledW();
        int uh = unscaledH();
        if (dragging >= 0 && guideX) {
            Ui.rect(uw / 2, 0, 1, uh, Ui.fade(accent, 0.8f));
        }
        if (dragging >= 0 && guideY) {
            Ui.rect(0, uh / 2, uw, 1, Ui.fade(accent, 0.8f));
        }
        HudElement[] all = HudElement.values();
        for (int i = 0; i < all.length; i++) {
            if (!cfg.visible[i]) {
                continue;
            }
            int[] b = box(i);
            all[i].drawAt(fontRendererObj, b[0], b[1]);
            boolean hovered = hitElement(mx / s, my / s) == i;
            boolean active = i == selected || i == dragging;
            Ui.outline(b[0] - 1, b[1] - 1, b[2] + 2, b[3] + 2,
                    Ui.fade(accent, active ? 1f : hovered ? 0.7f : 0.35f));
            Ui.text(fontRendererObj, all[i].label(), b[0], b[1] - 10,
                    Ui.fade(accent, active ? 1f : 0.7f), true);
        }
        GlStateManager.popMatrix();
    }

    private void drawBarButton(int[] r, String label, boolean primary) {
        boolean hover = inside(mouseX, mouseY, r);
        int fill = primary
                ? Ui.mix(Theme.accent(), 0xFF000000, hover ? 0.0f : 0.2f)
                : Ui.mix(Theme.panel(), 0xFFFFFFFF, hover ? 0.2f : 0.08f);
        Ui.rect(r[0], r[1], r[2], r[3], Ui.fade(fill, 1f));
        Ui.textCentered(fontRendererObj, label, r[0] + r[2] / 2, r[1] + (r[3] - 8) / 2,
                Ui.fade(primary ? Theme.panel() : Theme.text(), 1f), false);
    }

    private static boolean inside(int mx, int my, int[] r) {
        return mx >= r[0] && mx < r[0] + r[2] && my >= r[1] && my < r[1] + r[3];
    }

    @Override
    protected void mouseClicked(int mx, int my, int button) throws IOException {
        if (button == 0 && inside(mx, my, doneButton)) {
            back();
            return;
        }
        if (button == 0 && inside(mx, my, resetButton)) {
            HudConfig.get().resetLayout();
            HudConfig.get().save();
            return;
        }
        float s = globalScale();
        float ux = mx / s;
        float uy = my / s;
        int i = hitElement(ux, uy);
        if (i < 0) {
            selected = -1;
            return;
        }
        selected = i;
        HudConfig cfg = HudConfig.get();
        if (button == 1) {
            // Right-click puts this element back in its default place and size.
            cfg.posX[i] = 0.01f + 0.2f * (i / 4);
            cfg.posY[i] = 0.01f + 0.06f * (i % 4);
            cfg.scales[i] = 100;
            cfg.save();
        } else if (button == 0) {
            int[] b = box(i);
            dragging = i;
            grabX = ux - b[0];
            grabY = uy - b[1];
        }
    }

    @Override
    protected void mouseClickMove(int mx, int my, int button, long timeSinceLastClick) {
        if (dragging < 0) {
            return;
        }
        float s = globalScale();
        HudConfig cfg = HudConfig.get();
        int i = dragging;
        int[] b = box(i);
        int maxX = Math.max(0, unscaledW() - b[2]);
        int maxY = Math.max(0, unscaledH() - b[3]);
        float x = mx / s - grabX;
        float y = my / s - grabY;

        guideX = false;
        guideY = false;
        float fx = maxX == 0 ? 0f : x / maxX;
        float fy = maxY == 0 ? 0f : y / maxY;
        if (Math.abs(x) <= SNAP) {
            fx = 0f;
        } else if (Math.abs(x - maxX) <= SNAP) {
            fx = 1f;
        } else if (maxX > 0 && Math.abs(x - maxX / 2f) <= SNAP) {
            fx = 0.5f;
            guideX = true;
        }
        if (Math.abs(y) <= SNAP) {
            fy = 0f;
        } else if (Math.abs(y - maxY) <= SNAP) {
            fy = 1f;
        } else if (maxY > 0 && Math.abs(y - maxY / 2f) <= SNAP) {
            fy = 0.5f;
            guideY = true;
        }
        cfg.posX[i] = HudConfig.clampF(fx);
        cfg.posY[i] = HudConfig.clampF(fy);
    }

    @Override
    protected void mouseReleased(int mx, int my, int state) {
        if (dragging >= 0) {
            dragging = -1;
            guideX = false;
            guideY = false;
            HudConfig.get().save();
        }
    }

    /** The wheel resizes the element under the pointer. */
    @Override
    public void handleMouseInput() throws IOException {
        super.handleMouseInput();
        int wheel = Mouse.getEventDWheel();
        if (wheel == 0) {
            return;
        }
        float s = globalScale();
        int i = hitElement(mouseX / s, mouseY / s);
        if (i < 0) {
            return;
        }
        HudConfig cfg = HudConfig.get();
        cfg.scales[i] = HudConfig.clampInt(cfg.scales[i] + Integer.signum(wheel) * WHEEL_STEP,
                HudConfig.ELEMENT_SCALE_MIN, HudConfig.ELEMENT_SCALE_MAX);
        cfg.save();
    }

    @Override
    protected void keyTyped(char typedChar, int keyCode) throws IOException {
        if (keyCode == Keyboard.KEY_ESCAPE || keyCode == Keyboard.KEY_RSHIFT) {
            back();
            return;
        }
        if (selected < 0) {
            return;
        }
        int step = Keyboard.isKeyDown(Keyboard.KEY_LSHIFT) || Keyboard.isKeyDown(Keyboard.KEY_RSHIFT) ? 10 : 1;
        int dx = 0;
        int dy = 0;
        if (keyCode == Keyboard.KEY_LEFT) {
            dx = -step;
        } else if (keyCode == Keyboard.KEY_RIGHT) {
            dx = step;
        } else if (keyCode == Keyboard.KEY_UP) {
            dy = -step;
        } else if (keyCode == Keyboard.KEY_DOWN) {
            dy = step;
        } else {
            return;
        }
        HudConfig cfg = HudConfig.get();
        int[] b = box(selected);
        int maxX = Math.max(0, unscaledW() - b[2]);
        int maxY = Math.max(0, unscaledH() - b[3]);
        if (maxX > 0) {
            cfg.posX[selected] = HudConfig.clampF(cfg.posX[selected] + dx / (float) maxX);
        }
        if (maxY > 0) {
            cfg.posY[selected] = HudConfig.clampF(cfg.posY[selected] + dy / (float) maxY);
        }
        cfg.save();
    }

    private void back() {
        mc.displayGuiScreen(parent);
    }

    @Override
    public void onGuiClosed() {
        HudConfig.get().save();
    }
}
