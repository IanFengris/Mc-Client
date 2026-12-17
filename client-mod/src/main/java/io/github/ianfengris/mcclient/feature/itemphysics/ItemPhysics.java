package io.github.ianfengris.mcclient.feature.itemphysics;

import com.mojang.blaze3d.vertex.PoseStack;
import io.github.ianfengris.mcclient.module.Module;
import io.github.ianfengris.mcclient.setting.NumberSetting;
import org.joml.Quaternionf;

/** Dropped items lie on the ground and tumble while they fall, instead of hovering and turning. */
public final class ItemPhysics {
    private static final NumberSetting SPEED = new NumberSetting("speed", 1, 0, 3, 0.25);
    public static final Module MODULE = new Module("itemphysics", SPEED);

    private static final float QUARTER_TURN = (float) Math.PI / 2;
    private static final float RADIANS_PER_TICK = 0.3f;
    /** Reused, because this runs for every item in every frame. */
    private static final Quaternionf ROTATION = new Quaternionf();

    private ItemPhysics() {
    }

    /**
     * Stands in for the vanilla bobbing translation.
     *
     * @param block   true for 3D models, which rest upright; flat items lie down
     * @param resting on the ground or swimming, so it does not spin
     * @param yaw     a fixed random direction per item
     */
    public static void place(PoseStack pose, boolean block, boolean resting, float age, float yaw) {
        // Height of the model's centre above its origin in the vanilla "ground" transform.
        float centre = block ? 0.1875f : 0.125f;
        // Where that centre should be so that the model touches the ground.
        float height = block ? 0.125f : 0.04f;
        float tilt = block ? 0 : -QUARTER_TURN;
        if (!resting) {
            tilt += age * RADIANS_PER_TICK * (float) SPEED.value;
        }
        // Turn around the centre of the model, so it does not orbit around its origin.
        pose.translate(0, height, 0);
        ROTATION.rotationY(yaw).rotateX(tilt);
        //? if >=26.3 {
        pose.rotate(ROTATION);
        //?} else {
        /*pose.mulPose(ROTATION);
        *///?}
        pose.translate(0, -centre, 0);
    }
}
