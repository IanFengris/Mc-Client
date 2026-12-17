package io.github.ianfengris.mcclient.feature.waypoints;

import io.github.ianfengris.mcclient.mixin.waypoints.FovInvoker;
import net.minecraft.client.Camera;
import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.network.chat.Component;
import net.minecraft.world.phys.Vec3;

/** Game calls of the waypoints that differ between versions. */
final class Game {
    private Game() {
    }

    static String dimension(ClientLevel level) {
        //? if >=1.21.11 {
        return level.dimension().identifier().toString();
        //?} else {
        /*return level.dimension().location().toString();
        *///?}
    }

    static void message(Component text) {
        //? if >=26.1 {
        Minecraft.getInstance().player.sendOverlayMessage(text);
        //?} else {
        /*Minecraft.getInstance().player.displayClientMessage(text, true);
        *///?}
    }

    static Camera camera() {
        //? if >=26.2 {
        return Minecraft.getInstance().gameRenderer.mainCamera();
        //?} else {
        /*return Minecraft.getInstance().gameRenderer.getMainCamera();
        *///?}
    }

    static Vec3 position(Camera camera) {
        //? if >=1.21.11 {
        return camera.position();
        //?} else {
        /*return camera.getPosition();
        *///?}
    }

    static float yaw(Camera camera) {
        //? if >=1.21.11 {
        return camera.yRot();
        //?} else {
        /*return camera.getYRot();
        *///?}
    }

    static float pitch(Camera camera) {
        //? if >=1.21.11 {
        return camera.xRot();
        //?} else {
        /*return camera.getXRot();
        *///?}
    }

    /** The vertical field of view in degrees, with sprinting and other effects applied. */
    static double fov(Camera camera) {
        //? if >=26.1 {
        return ((FovInvoker) camera).mcclient$getFov();
        //?} else {
        /*return ((FovInvoker) Minecraft.getInstance().gameRenderer).mcclient$getFov(camera, 1, true);
        *///?}
    }
}
