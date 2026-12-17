package io.github.ianfengris.mcclient.feature.zoom;

import com.mojang.blaze3d.platform.InputConstants;
import io.github.ianfengris.mcclient.Platform;
import io.github.ianfengris.mcclient.module.Module;
import io.github.ianfengris.mcclient.setting.BoolSetting;
import io.github.ianfengris.mcclient.setting.KeySetting;
import io.github.ianfengris.mcclient.setting.NumberSetting;

/** Zooms while its key is held. The mouse wheel changes the strength until the key is released. */
public final class Zoom {
    private static final KeySetting KEY = new KeySetting("key", InputConstants.KEY_C);
    private static final NumberSetting STRENGTH = new NumberSetting("strength", 4, 2, 10, 1);
    private static final BoolSetting SMOOTH = new BoolSetting("smooth", true);
    public static final BoolSetting SLOW_MOUSE = new BoolSetting("slowMouse", true);
    public static final BoolSetting HIDE_HAND = new BoolSetting("hideHand", false);
    public static final Module MODULE = new Module("zoom", KEY, STRENGTH, SMOOTH, SLOW_MOUSE, HIDE_HAND);

    private static final double SMOOTH_SPEED = 14;
    private static double wheel;
    private static double current = 1;
    private static long lastUpdate;

    private Zoom() {
    }

    public static boolean isHeld() {
        return MODULE.enabled && Platform.screen() == null && Platform.isKeyDown(KEY.key);
    }

    /** Moves the zoom towards its target and returns it. Called whenever the field of view is calculated. */
    public static double update() {
        boolean held = isHeld();
        if (!held) {
            wheel = 0;
        }
        double target = held ? STRENGTH.value + wheel : 1;
        long now = System.nanoTime();
        // Based on elapsed time, so the speed does not depend on the frame rate.
        double progress = SMOOTH.value ? 1 - Math.exp(-SMOOTH_SPEED * (now - lastUpdate) / 1e9) : 1;
        lastUpdate = now;
        current += (target - current) * progress;
        return current;
    }

    /** The zoom of the last frame: 1 means not zoomed. */
    public static double current() {
        return current;
    }

    /** @return true when the wheel was used for the zoom, so the hotbar must not scroll */
    public static boolean scroll(double amount) {
        if (!isHeld()) {
            return false;
        }
        double wanted = Math.max(STRENGTH.min, Math.min(STRENGTH.max, STRENGTH.value + wheel + amount));
        wheel = wanted - STRENGTH.value;
        return true;
    }
}
