package io.github.ianfengris.mcclient.mixin.itemphysics;

import org.spongepowered.asm.mixin.Mixin;
//? if >=1.21.2 {
import io.github.ianfengris.mcclient.feature.itemphysics.RestingState;
import net.minecraft.client.renderer.entity.state.ItemEntityRenderState;
import org.spongepowered.asm.mixin.Unique;

@Mixin(ItemEntityRenderState.class)
abstract class ItemEntityRenderStateMixin implements RestingState {
    @Unique
    private boolean mcclient$resting;

    @Override
    public boolean mcclient$isResting() {
        return mcclient$resting;
    }

    @Override
    public void mcclient$setResting(boolean resting) {
        mcclient$resting = resting;
    }
}
//?} else {
/*import net.minecraft.client.renderer.entity.ItemEntityRenderer;

// Empty: there are no render states yet, but the mixin list is the same for every version.
@Mixin(ItemEntityRenderer.class)
abstract class ItemEntityRenderStateMixin {
}
*///?}
