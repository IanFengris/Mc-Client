package io.github.ianfengris.mcclient.mixin.zoom;

import io.github.ianfengris.mcclient.feature.zoom.Zoom;
//? if >=26.1 {
import net.minecraft.client.Camera;
//?} else {
/*import net.minecraft.client.renderer.GameRenderer;
*///?}
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/** Narrows the field of view of the world. The hand keeps its own, so it stays the same size. */
//? if >=26.1 {
@Mixin(Camera.class)
//?} else {
/*@Mixin(GameRenderer.class)
*///?}
public abstract class FovMixin {
    //? if >=26.1 {
    @Inject(method = "calculateFov", at = @At("RETURN"), cancellable = true)
    private void mcclient$zoom(CallbackInfoReturnable<Float> info) {
        if (!Zoom.MODULE.enabled) return;
        info.setReturnValue((float) (info.getReturnValueF() / Zoom.update()));
    }
    //?} else if >=1.21.2 {
    /*@Inject(method = "getFov", at = @At("RETURN"), cancellable = true)
    private void mcclient$zoom(net.minecraft.client.Camera camera, float partialTick, boolean world,
            CallbackInfoReturnable<Float> info) {
        if (!Zoom.MODULE.enabled || !world) return;
        info.setReturnValue((float) (info.getReturnValueF() / Zoom.update()));
    }
    *///?} else {
    /*@Inject(method = "getFov", at = @At("RETURN"), cancellable = true)
    private void mcclient$zoom(net.minecraft.client.Camera camera, float partialTick, boolean world,
            CallbackInfoReturnable<Double> info) {
        if (!Zoom.MODULE.enabled || !world) return;
        info.setReturnValue(info.getReturnValueD() / Zoom.update());
    }
    *///?}
}
