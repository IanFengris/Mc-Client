package io.github.ianfengris.mcclient.setting;

import com.google.gson.JsonElement;
import com.google.gson.JsonPrimitive;

/** A keyboard key. Defaults must come from {@code InputConstants}, because key codes differ between versions. */
public final class KeySetting extends Setting {
    public int key;

    public KeySetting(String id, int key) {
        super(id);
        this.key = key;
    }

    @Override
    public JsonElement save() {
        return new JsonPrimitive(key);
    }

    @Override
    public void load(JsonElement json) {
        key = json.getAsInt();
    }
}
