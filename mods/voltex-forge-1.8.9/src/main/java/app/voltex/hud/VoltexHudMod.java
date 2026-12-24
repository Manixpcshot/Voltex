package app.voltex.hud;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.ScaledResolution;
import net.minecraft.client.settings.KeyBinding;
import net.minecraftforge.client.event.RenderGameOverlayEvent;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.fml.client.registry.ClientRegistry;
import net.minecraftforge.fml.common.Mod;
import net.minecraftforge.fml.common.Mod.EventHandler;
import net.minecraftforge.fml.common.event.FMLInitializationEvent;
import net.minecraftforge.fml.common.eventhandler.SubscribeEvent;
import net.minecraftforge.fml.common.gameevent.TickEvent;
import org.lwjgl.input.Keyboard;
import org.lwjgl.input.Mouse;

import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Deque;
import java.util.List;

/** Voltex HUD for Forge 1.8.9: FPS / CPS / WASD overlay and a Right Shift settings screen. */
@Mod(modid = "voltexhud", name = "Voltex HUD", version = "0.1.0",
        clientSideOnly = true, acceptedMinecraftVersions = "[1.8.9]")
public final class VoltexHudMod {
    private static final long WINDOW_MS = 1000L;
    private static final int PAD = 4;
    private static final int LINE = 10;
    private static final int MARGIN = 6;
    private static final int BG = 0x80000000;
    private static final int TEXT = 0xFFFFFFFF;
    private static final int DIM = 0xFF8A93A8;
    private static final int LIT = 0xFF22D3EE;

    private static final Deque<Long> CLICKS = new ArrayDeque<Long>();
    private static boolean prevLeft;
    private static boolean prevRight;
    private static KeyBinding openKey;

    @EventHandler
    public void init(FMLInitializationEvent event) {
        HudConfig.load();
        openKey = new KeyBinding("key.voltex.open", Keyboard.KEY_RSHIFT, "key.categories.voltex");
        ClientRegistry.registerKeyBinding(openKey);
        MinecraftForge.EVENT_BUS.register(this);
    }

    @SubscribeEvent
    public void onTick(TickEvent.ClientTickEvent event) {
        if (event.phase != TickEvent.Phase.END) {
            return;
        }
        // Count left and right button presses (edge detection, once per tick).
        boolean left = Mouse.isButtonDown(0);
        boolean right = Mouse.isButtonDown(1);
        if ((left && !prevLeft) || (right && !prevRight)) {
            CLICKS.addLast(System.currentTimeMillis());
        }
        prevLeft = left;
        prevRight = right;

        Minecraft mc = Minecraft.getMinecraft();
        while (openKey.isPressed()) {
            if (mc.currentScreen == null) {
                mc.displayGuiScreen(new VoltexGui());
            }
        }
    }

    @SubscribeEvent
    public void onOverlay(RenderGameOverlayEvent.Post event) {
        if (event.type != RenderGameOverlayEvent.ElementType.TEXT) {
            return;
        }
        Minecraft mc = Minecraft.getMinecraft();
        if (mc.gameSettings.hideGUI || mc.fontRendererObj == null) {
            return;
        }
        HudConfig config = HudConfig.get();
        List<String> lines = new ArrayList<String>();
        if (config.showFps) {
            lines.add("FPS: " + Minecraft.getDebugFPS());
        }
        if (config.showCps) {
            lines.add("CPS: " + cps());
        }
        boolean withWasd = config.showWasd;
        if (lines.isEmpty() && !withWasd) {
            return;
        }

        int width = 0;
        for (String line : lines) {
            width = Math.max(width, mc.fontRendererObj.getStringWidth(line));
        }
        width = Math.max(width, withWasd ? 4 * 12 : 0);
        int rows = lines.size() + (withWasd ? 1 : 0);
        int height = rows * LINE + PAD * 2 - 2;

        ScaledResolution res = new ScaledResolution(mc);
        int screenW = res.getScaledWidth();
        int screenH = res.getScaledHeight();
        int x;
        int y;
        switch (config.corner) {
            case 1: x = screenW - width - PAD * 2 - MARGIN; y = MARGIN; break;
            case 2: x = MARGIN; y = screenH - height - MARGIN; break;
            case 3: x = screenW - width - PAD * 2 - MARGIN; y = screenH - height - MARGIN; break;
            default: x = MARGIN; y = MARGIN; break;
        }

        Gui.drawRect(x, y, x + width + PAD * 2, y + height, BG);
        int row = 0;
        for (String line : lines) {
            mc.fontRendererObj.drawStringWithShadow(line, x + PAD, y + PAD + row * LINE, TEXT);
            row++;
        }
        if (withWasd) {
            drawWasd(mc, x + PAD, y + PAD + row * LINE);
        }
    }

    private static void drawWasd(Minecraft mc, int x, int y) {
        String[] keys = {"W", "A", "S", "D"};
        int[] codes = {Keyboard.KEY_W, Keyboard.KEY_A, Keyboard.KEY_S, Keyboard.KEY_D};
        int cx = x;
        for (int i = 0; i < keys.length; i++) {
            boolean down = Keyboard.isKeyDown(codes[i]);
            mc.fontRendererObj.drawStringWithShadow(keys[i], cx, y, down ? LIT : DIM);
            cx += 12;
        }
    }

    /** Clicks in the last second. */
    static int cps() {
        long now = System.currentTimeMillis();
        while (!CLICKS.isEmpty() && now - CLICKS.peekFirst() > WINDOW_MS) {
            CLICKS.pollFirst();
        }
        return CLICKS.size();
    }
}
