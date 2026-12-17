package io.github.ianfengris.mcclient.setting;

import com.google.gson.JsonElement;
import net.minecraft.network.chat.Component;

/** A value the player can change in a module's settings screen and that is kept in the config file. */
public abstract class Setting {
    public final String id;

    Setting(String id) {
        this.id = id;
    }

    /** Translation key: {@code mcclient.<module>.<setting>}. */
    public Component name(String moduleId) {
        return Component.translatable("mcclient." + moduleId + "." + id);
    }

    public abstract JsonElement save();

    public abstract void load(JsonElement json);
}
