package app.voltex.hud;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.ScaledResolution;
import net.minecraft.client.settings.KeyBinding;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.client.event.RenderGameOverlayEvent;
import net.minecraftforge.fml.client.registry.ClientRegistry;
import net.minecraftforge.fml.common.Mod;
import net.minecraftforge.fml.common.Mod.EventHandler;
import net.minecraftforge.fml.common.event.FMLInitializationEvent;
import net.minecraftforge.fml.common.eventhandler.SubscribeEvent;
import net.minecraftforge.fml.common.gameevent.TickEvent;
import org.lwjgl.input.Keyboard;
import org.lwjgl.input.Mouse;

/** Voltex HUD for Forge 1.8.9: FPS / CPS / WASD overlay, a customizable menu and a HUD editor. */
@Mod(modid = "voltexhud", name = "Voltex HUD", version = "0.3.0",
        clientSideOnly = true, acceptedMinecraftVersions = "[1.8.9]")
public final class VoltexHudMod {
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

    /** Public so the menu can read the open key when it closes itself. */
    static int openKeyCode() {
        return openKey == null ? Keyboard.KEY_RSHIFT : openKey.getKeyCode();
    }

    @SubscribeEvent
    public void onTick(TickEvent.ClientTickEvent event) {
        if (event.phase != TickEvent.Phase.END) {
            return;
        }
        Minecraft mc = Minecraft.getMinecraft();
        HudElement.tickPlayer(mc.thePlayer);
        boolean left = Mouse.isButtonDown(0);
        boolean right = Mouse.isButtonDown(1);
        // Clicks inside the Voltex menu or HUD editor are not game clicks.
        if (mc.currentScreen == null && ((left && !prevLeft) || (right && !prevRight))) {
            HudElement.recordClick();
        }
        prevLeft = left;
        prevRight = right;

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
        if (mc.currentScreen instanceof VoltexGui || mc.currentScreen instanceof HudEditorGui) {
            return;
        }
        HudElement.renderAll(mc.fontRendererObj, new ScaledResolution(mc));
    }
}
