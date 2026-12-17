package io.github.ianfengris.mcclient.mixin.particles;

import io.github.ianfengris.mcclient.feature.particles.Particles;
import net.minecraft.client.particle.NoRenderParticle;
import net.minecraft.client.particle.Particle;
import net.minecraft.client.particle.ParticleEngine;
import net.minecraft.client.particle.TerrainParticle;
import net.minecraft.core.particles.ParticleOptions;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(ParticleEngine.class)
abstract class ParticleEngineMixin {
    /** The switches: the kind is only known here. */
    @Inject(method = "createParticle", at = @At("HEAD"), cancellable = true)
    private void mcclient$filterType(ParticleOptions options, double x, double y, double z,
            double xSpeed, double ySpeed, double zSpeed, CallbackInfoReturnable<Particle> callback) {
        if (!Particles.MODULE.enabled) return;
        if (!Particles.shows(options.getType())) {
            callback.setReturnValue(null);
        }
    }

    /** The amount: every visible particle comes through here, block debris included. */
    @Inject(method = "add", at = @At("HEAD"), cancellable = true)
    private void mcclient$thin(Particle particle, CallbackInfo callback) {
        if (!Particles.MODULE.enabled) return;
        // Invisible emitters spawn other particles; dropping one would lose a whole effect.
        if (particle instanceof NoRenderParticle) return;
        boolean hidden = particle instanceof TerrainParticle && !Particles.showsBlockDebris();
        if (hidden || !Particles.takeFromBudget()) {
            callback.cancel();
        }
    }
}
