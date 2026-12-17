package io.github.ianfengris.mcclient;

import io.github.ianfengris.mcclient.config.Config;
import io.github.ianfengris.mcclient.gui.MenuKey;
import io.github.ianfengris.mcclient.module.Module;
import io.github.ianfengris.mcclient.module.Modules;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;

public final class ClientMod implements ClientModInitializer {
    @Override
    public void onInitializeClient() {
        Config.load();
        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            MenuKey.tick();
            for (Module module : Modules.ALL) {
                if (module.enabled) {
                    module.tick(client);
                }
            }
        });
    }
}
