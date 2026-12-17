package io.github.ianfengris.mcclient.feature.viewmodel;

import io.github.ianfengris.mcclient.module.Module;

/** Changes how the hands and held items look in first person. */
public final class ViewModel extends Module {
    public static final Hand MAIN_HAND = new Hand("main");
    public static final Hand OFF_HAND = new Hand("off");
    public static final Module MODULE = new ViewModel();

    // Alternating main and off hand, so each gets its own column in the settings screen.
    private ViewModel() {
        super("viewmodel",
                MAIN_HAND.x, OFF_HAND.x,
                MAIN_HAND.y, OFF_HAND.y,
                MAIN_HAND.z, OFF_HAND.z,
                MAIN_HAND.scale, OFF_HAND.scale,
                MAIN_HAND.rotationX, OFF_HAND.rotationX,
                MAIN_HAND.rotationY, OFF_HAND.rotationY,
                MAIN_HAND.rotationZ, OFF_HAND.rotationZ);
    }

    @Override
    public boolean hasResetButton() {
        return true;
    }
}
