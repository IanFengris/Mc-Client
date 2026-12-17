package io.github.ianfengris.mcclient.mixin.viewmodel;

import com.llamalad7.mixinextras.sugar.Local;
import com.mojang.blaze3d.vertex.PoseStack;
import io.github.ianfengris.mcclient.feature.viewmodel.ViewModel;
import net.minecraft.client.Minecraft;
//? if >=26.3 {
import net.minecraft.client.renderer.FirstPersonHandsAndItemsRenderer;
//?} else {
/*import net.minecraft.client.renderer.ItemInHandRenderer;
*///?}
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.HumanoidArm;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Moves the pose right after the game saved it, so the game's own popPose undoes the change. */
//? if >=26.3 {
@Mixin(FirstPersonHandsAndItemsRenderer.class)
//?} else {
/*@Mixin(ItemInHandRenderer.class)
*///?}
abstract class ItemInHandMixin {
    //? if >=26.2 {
    @Inject(method = "submitArmWithItem", at = @At(value = "INVOKE",
    //?} else {
    /*@Inject(method = "renderArmWithItem", at = @At(value = "INVOKE",
    *///?}
            target = "Lcom/mojang/blaze3d/vertex/PoseStack;pushPose()V", shift = At.Shift.AFTER))
    private void moveHand(CallbackInfo info, @Local(argsOnly = true) InteractionHand hand,
            @Local(argsOnly = true) PoseStack pose) {
        if (!ViewModel.MODULE.enabled) {
            return;
        }
        HumanoidArm mainArm = Minecraft.getInstance().options.mainHand().get();
        if (hand == InteractionHand.MAIN_HAND) {
            ViewModel.MAIN_HAND.apply(pose, mainArm);
        } else {
            ViewModel.OFF_HAND.apply(pose, mainArm.getOpposite());
        }
    }
}
