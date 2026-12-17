package io.github.ianfengris.mcclient.setting;

import com.google.gson.JsonElement;
import com.google.gson.JsonPrimitive;

public final class BoolSetting extends Setting {
    public boolean value;

    public BoolSetting(String id, boolean value) {
        super(id);
        this.value = value;
    }

    @Override
    public JsonElement save() {
        return new JsonPrimitive(value);
    }

    @Override
    public void load(JsonElement json) {
        value = json.getAsBoolean();
    }
}
