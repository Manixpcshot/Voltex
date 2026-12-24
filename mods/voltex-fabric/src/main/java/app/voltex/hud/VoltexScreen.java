package app.voltex.hud;

import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.gui.screen.Screen;
import net.minecraft.client.gui.widget.ButtonWidget;
import net.minecraft.text.Text;

/** Opened with Right Shift. Toggles the HUD parts and picks its corner. */
public final class VoltexScreen extends Screen {
    private static final int W = 200;
    private static final int H = 20;
    private static final int GAP = 6;

    public VoltexScreen() {
        super(Text.literal("Voltex HUD"));
    }

    @Override
    protected void init() {
        HudConfig config = HudConfig.get();
        int x = width / 2 - W / 2;
        int y = height / 2 - 60;

        addDrawableChild(toggle("FPS", () -> config.showFps, v -> config.showFps = v, x, y));
        addDrawableChild(toggle("CPS", () -> config.showCps, v -> config.showCps = v, x, y + (H + GAP)));
        addDrawableChild(toggle("WASD", () -> config.showWasd, v -> config.showWasd = v, x, y + 2 * (H + GAP)));

        ButtonWidget corner = ButtonWidget.builder(cornerText(config), button -> {
            config.corner = (config.corner + 1) % HudConfig.CORNERS.length;
            button.setMessage(cornerText(config));
        }).dimensions(x, y + 3 * (H + GAP), W, H).build();
        addDrawableChild(corner);

        addDrawableChild(ButtonWidget.builder(Text.literal("Done"), button -> close())
                .dimensions(x, y + 4 * (H + GAP) + 6, W, H).build());
    }

    private static Text cornerText(HudConfig config) {
        return Text.literal("Corner: " + HudConfig.CORNERS[config.corner]);
    }

    private static ButtonWidget toggle(String label, java.util.function.BooleanSupplier get,
                                       java.util.function.Consumer<Boolean> set, int x, int y) {
        return ButtonWidget.builder(stateText(label, get.getAsBoolean()), button -> {
            boolean next = !get.getAsBoolean();
            set.accept(next);
            button.setMessage(stateText(label, next));
        }).dimensions(x, y, W, H).build();
    }

    private static Text stateText(String label, boolean on) {
        return Text.literal(label + ": " + (on ? "ON" : "OFF"));
    }

    @Override
    public void render(DrawContext ctx, int mouseX, int mouseY, float delta) {
        ctx.fill(0, 0, width, height, 0xCC0D0F1A);
        ctx.drawCenteredTextWithShadow(textRenderer, title, width / 2, height / 2 - 84, 0xFFFFFFFF);
        super.render(ctx, mouseX, mouseY, delta);
    }

    @Override
    public void close() {
        HudConfig.get().save();
        super.close();
    }

    @Override
    public boolean shouldPause() {
        return false;
    }
}
