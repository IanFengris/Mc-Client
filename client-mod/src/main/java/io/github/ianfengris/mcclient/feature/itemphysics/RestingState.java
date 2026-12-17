package io.github.ianfengris.mcclient.feature.itemphysics;

/** Added to the item's render state (1.21.2 and newer), which does not know whether the item is on the ground. */
public interface RestingState {
    boolean mcclient$isResting();

    void mcclient$setResting(boolean resting);
}
