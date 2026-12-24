package app.voltex.hud;

import java.util.ArrayList;
import java.util.List;

import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.render.RenderTickCounter;
import org.lwjgl.glfw.GLFW;

/** Draws the FPS / CPS / WASD panel in the chosen corner. */
final class Hud {
    private static final int PAD = 4;
    private static final int LINE = 10;
    private static final int BG = 0x80000000;
    private static final int TEXT = 0xFFFFFFFF;
    private static final int DIM = 0xFF8A93A8;
    private static final int LIT = 0xFF22D3EE;

    private Hud() {
    }

    static void render(DrawContext ctx, RenderTickCounter tickCounter) {
        MinecraftClient client = VoltexMod.client();
        if (client.options.hudHidden || client.textRenderer == null) {
            return;
        }
        HudConfig config = HudConfig.get();

        List<String> lines = new ArrayList<>();
        if (config.showFps) {
            lines.add("FPS: " + client.getCurrentFps());
        }
        if (config.showCps) {
            lines.add("CPS: " + HudStats.cps());
        }
        boolean withWasd = config.showWasd;
        if (lines.isEmpty() && !withWasd) {
            return;
        }

        int width = 0;
        for (String line : lines) {
            width = Math.max(width, client.textRenderer.getWidth(line));
        }
        int wasdWidth = withWasd ? 4 * 12 : 0;
        width = Math.max(width, wasdWidth);
        int rows = lines.size() + (withWasd ? 1 : 0);
        int height = rows * LINE + PAD * 2 - 2;

        int screenW = client.getWindow().getScaledWidth();
        int screenH = client.getWindow().getScaledHeight();
        int margin = 6;
        int x;
        int y;
        switch (config.corner) {
            case 1 -> { x = screenW - width - PAD * 2 - margin; y = margin; }
            case 2 -> { x = margin; y = screenH - height - margin; }
            case 3 -> { x = screenW - width - PAD * 2 - margin; y = screenH - height - margin; }
            default -> { x = margin; y = margin; }
        }

        ctx.fill(x, y, x + width + PAD * 2, y + height, BG);
        int row = 0;
        for (String line : lines) {
            ctx.drawText(client.textRenderer, line, x + PAD, y + PAD + row * LINE, TEXT, true);
            row++;
        }
        if (withWasd) {
            drawWasd(ctx, client, x + PAD, y + PAD + row * LINE);
        }
    }

    private static void drawWasd(DrawContext ctx, MinecraftClient client, int x, int y) {
        long window = client.getWindow().getHandle();
        String[] keys = {"W", "A", "S", "D"};
        int[] codes = {GLFW.GLFW_KEY_W, GLFW.GLFW_KEY_A, GLFW.GLFW_KEY_S, GLFW.GLFW_KEY_D};
        int cx = x;
        for (int i = 0; i < keys.length; i++) {
            boolean down = GLFW.glfwGetKey(window, codes[i]) == GLFW.GLFW_PRESS;
            ctx.drawText(client.textRenderer, keys[i], cx, y, down ? LIT : DIM, true);
            cx += 12;
        }
    }
}
