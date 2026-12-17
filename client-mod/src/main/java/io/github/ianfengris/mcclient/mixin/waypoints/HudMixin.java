package io.github.ianfengris.mcclient.mixin.waypoints;

import io.github.ianfengris.mcclient.feature.minimap.Minimap;
import io.github.ianfengris.mcclient.feature.waypoints.HudCanvas;
import io.github.ianfengris.mcclient.feature.waypoints.WaypointLabels;
import io.github.ianfengris.mcclient.feature.waypoints.Waypoints;
import net.minecraft.client.Minecraft;
//? if <26.4 {
/*import net.minecraft.client.DeltaTracker;
*///?}
//? if >=26.1 {
import net.minecraft.client.gui.GuiGraphicsExtractor;
//?} else {
/*import net.minecraft.client.gui.GuiGraphics;
*///?}
//? if >=26.2 {
import net.minecraft.client.gui.Hud;
//?} else {
/*import net.minecraft.client.gui.Gui;
*///?}
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Draws the waypoint labels and the minimap after the game's own HUD. */
//? if >=26.2 {
@Mixin(Hud.class)
//?} else {
/*@Mixin(Gui.class)
*///?}
public class HudMixin {
    @Unique
    private final HudCanvas mcclient$canvas = new HudCanvas();

    //? if >=26.4 {
    @Inject(method = "extractRenderState", at = @At("TAIL"))
    private void mcclient$draw(GuiGraphicsExtractor graphics, CallbackInfo info) {
    //?} else if >=26.1 {
    /*@Inject(method = "extractRenderState", at = @At("TAIL"))
    private void mcclient$draw(GuiGraphicsExtractor graphics, DeltaTracker delta, CallbackInfo info) {
    *///?} else {
    /*@Inject(method = "render", at = @At("TAIL"))
    private void mcclient$draw(GuiGraphics graphics, DeltaTracker delta, CallbackInfo info) {
    *///?}
        if (!Minimap.MODULE.enabled && !Waypoints.MODULE.enabled) {
            return;
        }
        Minecraft client = Minecraft.getInstance();
        //? if >=26.2 {
        Hud hud = (Hud) (Object) this;
        boolean hidden = hud.isHidden() || hud.getDebugOverlay().showDebugScreen();
        //?} else {
        /*boolean hidden = client.options.hideGui || ((Gui) (Object) this).getDebugOverlay().showDebugScreen();
        *///?}
        if (hidden || client.level == null || client.player == null) {
            return;
        }
        if (Waypoints.MODULE.enabled) {
            WaypointLabels.draw(mcclient$canvas.of(graphics));
        }
        if (Minimap.MODULE.enabled) {
            Minimap.MODULE.draw(mcclient$canvas.of(graphics));
        }
    }
}
