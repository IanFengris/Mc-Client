package io.github.ianfengris.mcclient.mixin.ownnametag;

import com.llamalad7.mixinextras.sugar.Local;
import io.github.ianfengris.mcclient.Platform;
import io.github.ianfengris.mcclient.feature.ownnametag.OwnNameTag;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.client.renderer.entity.LivingEntityRenderer;
import net.minecraft.world.entity.LivingEntity;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/** The game never shows the name tag of the camera entity, so allow it for the player in third person. */
@Mixin(LivingEntityRenderer.class)
abstract class LivingEntityRendererMixin {
    //? if >=1.21.2 {
    @Inject(method = "shouldShowName(Lnet/minecraft/world/entity/LivingEntity;D)Z", at = @At("HEAD"), cancellable = true)
    //?} else {
    /*@Inject(method = "shouldShowName(Lnet/minecraft/world/entity/LivingEntity;)Z", at = @At("HEAD"), cancellable = true)
    *///?}
    private void showOwnName(CallbackInfoReturnable<Boolean> result, @Local(argsOnly = true) LivingEntity entity) {
        if (!OwnNameTag.MODULE.enabled) {
            return;
        }
        Minecraft client = Minecraft.getInstance();
        if (entity != client.player || client.options.getCameraType().isFirstPerson()) {
            return;
        }
        //? if >=26.2 {
        boolean hudHidden = client.gui.hud.isHidden();
        //?} else {
        /*boolean hudHidden = !Minecraft.renderNames();
        *///?}
        // Container screens draw a preview of the player, which should not carry a tag.
        if (!hudHidden && !(Platform.screen() instanceof AbstractContainerScreen<?>)
                && !entity.isInvisibleTo(client.player) && !entity.isVehicle()) {
            result.setReturnValue(true);
        }
    }
}
