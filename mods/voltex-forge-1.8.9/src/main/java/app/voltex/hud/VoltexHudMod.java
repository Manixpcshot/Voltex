package app.voltex.hud;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiIngameMenu;
import net.minecraft.client.gui.GuiMainMenu;
import net.minecraft.client.gui.ScaledResolution;
import net.minecraft.client.settings.KeyBinding;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.client.event.GuiOpenEvent;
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
@Mod(modid = "voltexhud", name = "Voltex HUD", version = "0.7.0",
        clientSideOnly = true, acceptedMinecraftVersions = "[1.8.9]")
public final class VoltexHudMod {
    /** Shown on the menus and in the Voltex window. Keep in step with the mod version above. */
    static final String VERSION = "0.7.0";
    private static KeyBinding openKey;
    /** Last frame's state for each element's shortcut, so a held key toggles only once. */
    private static final boolean[] prevShortcut = new boolean[HudElement.values().length];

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
        handleShortcuts(mc);

        while (openKey.isPressed()) {
            if (mc.currentScreen == null) {
                mc.displayGuiScreen(new VoltexGui(null));
            }
        }
    }

    /**
     * Swaps the vanilla title and pause screens for the Voltex ones, when the
     * "custom menus" option is on. Only the screen object is replaced, so the
     * game keeps opening the same screens at the same moments.
     */
    @SubscribeEvent
    public void onGuiOpen(GuiOpenEvent event) {
        if (!HudConfig.get().customMenus) {
            return;
        }
        if (event.gui instanceof GuiMainMenu) {
            event.gui = new VoltexMainMenu();
        } else if (event.gui instanceof GuiIngameMenu) {
            event.gui = new VoltexPauseMenu();
        }
    }

    /** A bound key shows or hides its element. Ignored while any screen is open. */
    private static void handleShortcuts(Minecraft mc) {
        HudConfig cfg = HudConfig.get();
        boolean changed = false;
        for (HudElement element : HudElement.values()) {
            int i = element.ordinal();
            int code = cfg.keys[i];
            boolean down = code != 0 && mc.currentScreen == null && Keyboard.isKeyDown(code);
            if (down && !prevShortcut[i]) {
                cfg.visible[i] = !cfg.visible[i];
                changed = true;
            }
            prevShortcut[i] = down;
        }
        if (changed) {
            cfg.save();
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
        // The editor draws its own elements. The menu keeps the HUD visible behind it, so changes show live.
        if (mc.currentScreen instanceof HudEditorGui) {
            return;
        }
        HudElement.renderAll(mc.fontRendererObj, new ScaledResolution(mc));
    }
}
