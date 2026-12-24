package app.voltex.hud;

import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.option.KeyBinding;
import net.minecraft.client.util.InputUtil;
import org.lwjgl.glfw.GLFW;

/** Entry point: HUD overlay plus a Right Shift key that opens the settings screen. */
public final class VoltexMod implements ClientModInitializer {
    public static final String MOD_ID = "voltex";

    private static KeyBinding openKey;

    @Override
    public void onInitializeClient() {
        HudConfig.load();

        openKey = KeyBindingHelper.registerKeyBinding(new KeyBinding(
                "key.voltex.open",
                InputUtil.Type.KEYSYM,
                GLFW.GLFW_KEY_RIGHT_SHIFT,
                "key.categories.voltex"
        ));

        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (openKey.wasPressed()) {
                if (client.currentScreen == null) {
                    client.setScreen(new VoltexScreen());
                }
            }
        });

        HudRenderCallback.EVENT.register(Hud::render);
    }

    static MinecraftClient client() {
        return MinecraftClient.getInstance();
    }
}
