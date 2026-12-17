package io.github.ianfengris.mcclient.mixin.zoom;

import io.github.ianfengris.mcclient.feature.zoom.Zoom;
import net.minecraft.client.MouseHandler;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(MouseHandler.class)
public abstract class MouseHandlerMixin {
    @Shadow
    private double accumulatedDX;
    @Shadow
    private double accumulatedDY;

    @Inject(method = "turnPlayer", at = @At("HEAD"))
    private void mcclient$slowMouse(CallbackInfo info) {
        if (!Zoom.MODULE.enabled || !Zoom.SLOW_MOUSE.value) return;
        accumulatedDX /= Zoom.current();
        accumulatedDY /= Zoom.current();
    }

    @Inject(method = "onScroll", at = @At("HEAD"), cancellable = true)
    private void mcclient$zoomWithWheel(long window, double horizontal, double vertical, CallbackInfo info) {
        if (!Zoom.MODULE.enabled) return;
        if (Zoom.scroll(vertical)) {
            info.cancel();
        }
    }
}
