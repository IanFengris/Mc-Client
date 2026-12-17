package io.github.ianfengris.mcclient.mixin.reconnect;

import io.github.ianfengris.mcclient.feature.reconnect.Reconnect;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.ConnectScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.client.multiplayer.TransferState;
import net.minecraft.client.multiplayer.resolver.ServerAddress;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Also catches servers that refuse the player before the world is loaded. */
@Mixin(ConnectScreen.class)
public abstract class ConnectScreenMixin {
    @Inject(method = "startConnecting", at = @At("HEAD"))
    private static void mcclient$remember(Screen parent, Minecraft client, ServerAddress address, ServerData server,
            boolean quickPlay, TransferState transfer, CallbackInfo info) {
        if (!Reconnect.MODULE.enabled) return;
        Reconnect.remember(address, server);
    }
}
