package io.github.ianfengris.mcclient.feature.particles;

import io.github.ianfengris.mcclient.module.Module;
import io.github.ianfengris.mcclient.setting.BoolSetting;
import io.github.ianfengris.mcclient.setting.NumberSetting;
import io.github.ianfengris.mcclient.setting.Setting;
import java.util.ArrayList;
import java.util.IdentityHashMap;
import java.util.List;
import java.util.Map;
import net.minecraft.core.particles.ParticleType;
import net.minecraft.core.particles.ParticleTypes;

/** Shows fewer particles: a share of all of them, and switches for the common kinds. */
public final class Particles {
    private static final NumberSetting AMOUNT = new NumberSetting("amount", 100, 0, 100, 5);
    /** Not in the type map: breaking, hitting and sprinting debris is recognised by its class. */
    private static final BoolSetting BLOCKS = new BoolSetting("blocks", true);
    private static final Map<ParticleType<?>, BoolSetting> SWITCHES = new IdentityHashMap<>();
    private static final List<Setting> SETTINGS = new ArrayList<>(List.of(AMOUNT, BLOCKS));
    private static int budget;

    static {
        // Fireworks must stay out: the game crashes if their particles are not created.
        add("explosions", ParticleTypes.EXPLOSION, ParticleTypes.EXPLOSION_EMITTER, ParticleTypes.POOF);
        add("smoke", ParticleTypes.SMOKE, ParticleTypes.LARGE_SMOKE, ParticleTypes.WHITE_SMOKE,
                ParticleTypes.CAMPFIRE_COSY_SMOKE, ParticleTypes.CAMPFIRE_SIGNAL_SMOKE);
        add("flames", ParticleTypes.FLAME, ParticleTypes.SMALL_FLAME, ParticleTypes.SOUL_FIRE_FLAME);
        add("rain", ParticleTypes.RAIN);
        add("potions", ParticleTypes.ENTITY_EFFECT, ParticleTypes.EFFECT, ParticleTypes.INSTANT_EFFECT);
        add("crits", ParticleTypes.CRIT, ParticleTypes.ENCHANTED_HIT);
        add("attacks", ParticleTypes.SWEEP_ATTACK, ParticleTypes.DAMAGE_INDICATOR);
        add("portal", ParticleTypes.PORTAL, ParticleTypes.REVERSE_PORTAL);
        add("drips", ParticleTypes.DRIPPING_WATER, ParticleTypes.FALLING_WATER,
                ParticleTypes.DRIPPING_LAVA, ParticleTypes.FALLING_LAVA, ParticleTypes.LANDING_LAVA);
        add("bubbles", ParticleTypes.BUBBLE, ParticleTypes.BUBBLE_POP, ParticleTypes.BUBBLE_COLUMN_UP);
        add("enchanting", ParticleTypes.ENCHANT);
        add("totem", ParticleTypes.TOTEM_OF_UNDYING);
    }

    public static final Module MODULE = new Module("particles", SETTINGS.toArray(Setting[]::new));

    private Particles() {
    }

    private static void add(String id, ParticleType<?>... types) {
        BoolSetting setting = new BoolSetting(id, true);
        SETTINGS.add(setting);
        for (ParticleType<?> type : types) {
            SWITCHES.put(type, setting);
        }
    }

    public static boolean shows(ParticleType<?> type) {
        BoolSetting setting = SWITCHES.get(type);
        return setting == null || setting.value;
    }

    public static boolean showsBlockDebris() {
        return BLOCKS.value;
    }

    /** Lets the chosen percentage through, evenly spread and without random numbers. */
    public static boolean takeFromBudget() {
        budget += (int) AMOUNT.value;
        if (budget < 100) {
            return false;
        }
        budget -= 100;
        return true;
    }
}
