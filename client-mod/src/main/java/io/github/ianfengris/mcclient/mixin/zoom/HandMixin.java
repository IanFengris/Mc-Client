package io.github.ianfengris.mcclient.mixin.zoom;

import io.github.ianfengris.mcclient.feature.zoom.Zoom;
//? if >=26.3 {
import net.minecraft.client.renderer.FirstPersonHandsAndItemsRenderer;
//?} else {
/*import net.minecraft.client.renderer.ItemInHandRenderer;
*///?}
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Hides hand and held item while zoomed, if the player wants that. */
//? if >=26.3 {
@Mixin(FirstPersonHandsAndItemsRenderer.class)
//?} else {
/*@Mixin(ItemInHandRenderer.class)
*///?}
public abstract class HandMixin {
    //? if >=26.2 {
    @Inject(method = "submitHandsWithItems", at = @At("HEAD"), cancellable = true)
    //?} else {
    /*@Inject(method = "renderHandsWithItems", at = @At("HEAD"), cancellable = true)
    *///?}
    private void mcclient$hideHand(CallbackInfo info) {
        if (!Zoom.MODULE.enabled || !Zoom.HIDE_HAND.value) return;
        if (Zoom.isHeld()) {
            info.cancel();
        }
    }
}
