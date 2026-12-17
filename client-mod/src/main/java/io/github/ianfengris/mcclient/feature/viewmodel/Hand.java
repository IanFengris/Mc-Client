package io.github.ianfengris.mcclient.feature.viewmodel;

import com.mojang.blaze3d.vertex.PoseStack;
import io.github.ianfengris.mcclient.setting.NumberSetting;
import net.minecraft.world.entity.HumanoidArm;
import org.joml.Quaternionf;

/** Position, size and rotation of one hand. */
public final class Hand {
    // Where the game puts a held item: the point to rotate and scale around.
    private static final float ITEM_X = 0.56f;
    private static final float ITEM_Y = -0.52f;
    private static final float ITEM_Z = -0.72f;
    private static final Quaternionf ROTATION = new Quaternionf();

    final NumberSetting x, y, z, scale, rotationX, rotationY, rotationZ;

    Hand(String prefix) {
        x = offset(prefix + "X");
        y = offset(prefix + "Y");
        z = offset(prefix + "Z");
        scale = new NumberSetting(prefix + "Scale", 1, 0.1, 2, 0.05);
        rotationX = angle(prefix + "RotationX");
        rotationY = angle(prefix + "RotationY");
        rotationZ = angle(prefix + "RotationZ");
    }

    private static NumberSetting offset(String id) {
        return new NumberSetting(id, 0, -2, 2, 0.05);
    }

    private static NumberSetting angle(String id) {
        return new NumberSetting(id, 0, -180, 180, 5);
    }

    public void apply(PoseStack pose, HumanoidArm arm) {
        float pivotX = arm == HumanoidArm.RIGHT ? ITEM_X : -ITEM_X;
        float size = (float) scale.value;
        ROTATION.rotationXYZ(radians(rotationX), radians(rotationY), radians(rotationZ));
        pose.translate((float) x.value, (float) y.value, (float) z.value);
        pose.rotateAround(ROTATION, pivotX, ITEM_Y, ITEM_Z);
        pose.translate(pivotX, ITEM_Y, ITEM_Z);
        pose.scale(size, size, size);
        pose.translate(-pivotX, -ITEM_Y, -ITEM_Z);
    }

    private static float radians(NumberSetting degrees) {
        return (float) Math.toRadians(degrees.value);
    }
}
