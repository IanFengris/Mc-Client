package io.github.ianfengris.mcclient.mixin.waypoints;

import net.minecraft.client.Camera;
//? if <26.1 {
/*import net.minecraft.client.renderer.GameRenderer;
*///?}
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Invoker;

/** The field of view the frame is drawn with, needed to place waypoint labels. */
//? if >=26.1 {
@Mixin(Camera.class)
public interface FovInvoker {
    @Invoker("getFov")
    float mcclient$getFov();
}
//?} else if >=1.21.2 {
/*@Mixin(GameRenderer.class)
public interface FovInvoker {
    @Invoker("getFov")
    float mcclient$getFov(Camera camera, float partialTick, boolean useFovSetting);
}
*///?} else {
/*@Mixin(GameRenderer.class)
public interface FovInvoker {
    @Invoker("getFov")
    double mcclient$getFov(Camera camera, float partialTick, boolean useFovSetting);
}
*///?}
