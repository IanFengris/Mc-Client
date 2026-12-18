package io.github.ianfengris.mcclient.mixin.reconnect;

import io.github.ianfengris.mcclient.feature.reconnect.Reconnect;
import io.github.ianfengris.mcclient.gui.widget.StyledButton;
import net.minecraft.client.gui.layouts.LinearLayout;
import net.minecraft.client.gui.screens.DisconnectedScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Adds the reconnect buttons below the ones of the game. */
@Mixin(DisconnectedScreen.class)
public abstract class DisconnectedScreenMixin extends Screen {
    @Shadow
    @Final
    private Screen parent;
    @Shadow
    @Final
    private LinearLayout layout;

    private DisconnectedScreenMixin(Component title) {
        super(title);
    }

    @Shadow
    protected abstract void repositionElements();

    @Inject(method = "init", at = @At("TAIL"))
    private void mcclient$addReconnect(CallbackInfo info) {
        if (!Reconnect.MODULE.enabled) return;
        for (StyledButton button : Reconnect.buttons(this, parent)) {
            addRenderableWidget(layout.addChild(button));
        }
        layout.arrangeElements();
        repositionElements();
    }
}
