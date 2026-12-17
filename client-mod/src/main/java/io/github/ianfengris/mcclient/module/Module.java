package io.github.ianfengris.mcclient.module;

import io.github.ianfengris.mcclient.setting.Setting;
import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.network.chat.Component;

/** One feature in the Right-Shift menu. Mixins check {@link #enabled} and return early when it is off. */
public class Module {
    public final String id;
    public final List<Setting> settings;
    public boolean enabled;

    public Module(String id, Setting... settings) {
        this.id = id;
        this.settings = List.of(settings);
    }

    public Component name() {
        return Component.translatable("mcclient." + id);
    }

    /** One line for the card in the menu. */
    public Component description() {
        return Component.translatable("mcclient.module." + id + ".description");
    }

    /** Whether the settings screen offers to put all numbers back to their defaults. */
    public boolean hasResetButton() {
        return false;
    }

    /** Runs once per game tick while the module is on. */
    public void tick(Minecraft client) {
    }
}
