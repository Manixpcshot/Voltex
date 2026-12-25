package app.voltex.hud;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.ScaledResolution;
import net.minecraft.client.settings.KeyBinding;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.client.event.MouseEvent;
import net.minecraftforge.client.event.RenderGameOverlayEvent;
import net.minecraftforge.fml.client.registry.ClientRegistry;
import net.minecraftforge.fml.common.Mod;
import net.minecraftforge.fml.common.Mod.EventHandler;
import net.minecraftforge.fml.common.event.FMLInitializationEvent;
import net.minecraftforge.fml.common.eventhandler.SubscribeEvent;
import net.minecraftforge.fml.common.gameevent.TickEvent;
import org.lwjgl.input.Keyboard;

/** Voltex HUD for Forge 1.8.9: FPS / CPS / WASD overlay, a customizable menu and a HUD editor. */
@Mod(modid = "voltexhud", name = "Voltex HUD", version = "0.3.1",
        clientSideOnly = true, acceptedMinecraftVersions = "[1.8.9]")
public final class VoltexHudMod {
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

        while (openKey.isPressed()) {
            if (mc.currentScreen == null) {
                mc.displayGuiScreen(new VoltexGui());
            }
        }
    }

    /**
     * Counts CPS from every button press event, not from a per-tick poll. A poll
     * runs 20 times a second and merges clicks that land in the same tick.
     * Clicks inside the Voltex menu or HUD editor are not game clicks.
     */
    @SubscribeEvent
    public void onMouse(MouseEvent event) {
        if (!event.buttonstate || (event.button != 0 && event.button != 1)) {
            return;
        }
        if (Minecraft.getMinecraft().currentScreen == null) {
            HudElement.recordClick();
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
