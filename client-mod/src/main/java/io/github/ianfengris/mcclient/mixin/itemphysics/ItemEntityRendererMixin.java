package io.github.ianfengris.mcclient.mixin.itemphysics;

import com.mojang.blaze3d.vertex.PoseStack;
import io.github.ianfengris.mcclient.feature.itemphysics.ItemPhysics;
import net.minecraft.client.renderer.entity.ItemEntityRenderer;
import net.minecraft.world.entity.item.ItemEntity;
//? if >=1.21.2 {
import io.github.ianfengris.mcclient.feature.itemphysics.RestingState;
import net.minecraft.client.renderer.entity.state.ItemEntityRenderState;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
//?} else {
/*import net.minecraft.client.renderer.entity.ItemRenderer;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Shadow;
*///?}
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Redirect;

/** Replaces the bobbing with our placement and turns off the vanilla spin. */
@Mixin(ItemEntityRenderer.class)
abstract class ItemEntityRendererMixin {
    //? if >=1.21.2 {
    @Inject(method = "extractRenderState(Lnet/minecraft/world/entity/item/ItemEntity;Lnet/minecraft/client/renderer/entity/state/ItemEntityRenderState;F)V",
            at = @At("TAIL"))
    private void mcclient$extractResting(ItemEntity entity, ItemEntityRenderState state, float partialTick, CallbackInfo callback) {
        if (!ItemPhysics.MODULE.enabled) return;
        ((RestingState) state).mcclient$setResting(entity.onGround() || entity.isInWater());
    }

    //? if >=1.21.9 {
    @Redirect(method = "submit", at = @At(value = "INVOKE", target = "Lcom/mojang/blaze3d/vertex/PoseStack;translate(FFF)V"))
    //?} else {
    /*@Redirect(method = "render", at = @At(value = "INVOKE", target = "Lcom/mojang/blaze3d/vertex/PoseStack;translate(FFF)V"))
    *///?}
    private void mcclient$place(PoseStack pose, float x, float y, float z, ItemEntityRenderState state) {
        if (!ItemPhysics.MODULE.enabled) {
            pose.translate(x, y, z);
            return;
        }
        //? if >=1.21.5 {
        boolean block = state.item.usesBlockLight();
        //?} else if >=1.21.4 {
        /*boolean block = state.item.isGui3d();
        *///?} else {
        /*boolean block = state.itemModel.isGui3d();
        *///?}
        ItemPhysics.place(pose, block, ((RestingState) state).mcclient$isResting(), state.ageInTicks, state.bobOffset);
    }

    //? if >=1.21.9 {
    @Redirect(method = "submit", at = @At(value = "INVOKE", target = "Lnet/minecraft/world/entity/item/ItemEntity;getSpin(FF)F"))
    //?} else {
    /*@Redirect(method = "render", at = @At(value = "INVOKE", target = "Lnet/minecraft/world/entity/item/ItemEntity;getSpin(FF)F"))
    *///?}
    private float mcclient$noSpin(float age, float bobOffset) {
        return ItemPhysics.MODULE.enabled ? 0 : ItemEntity.getSpin(age, bobOffset);
    }
    //?} else {
    /*@Shadow
    @Final
    private ItemRenderer itemRenderer;

    @Redirect(method = "render", at = @At(value = "INVOKE", target = "Lcom/mojang/blaze3d/vertex/PoseStack;translate(FFF)V"))
    private void mcclient$place(PoseStack pose, float x, float y, float z, ItemEntity entity, float yaw, float partialTick) {
        if (!ItemPhysics.MODULE.enabled) {
            pose.translate(x, y, z);
            return;
        }
        boolean block = itemRenderer.getModel(entity.getItem(), entity.level(), null, entity.getId()).isGui3d();
        ItemPhysics.place(pose, block, entity.onGround() || entity.isInWater(), entity.getAge() + partialTick, entity.bobOffs);
    }

    @Redirect(method = "render", at = @At(value = "INVOKE", target = "Lnet/minecraft/world/entity/item/ItemEntity;getSpin(F)F"))
    private float mcclient$noSpin(ItemEntity entity, float partialTick) {
        return ItemPhysics.MODULE.enabled ? 0 : entity.getSpin(partialTick);
    }
    *///?}
}
