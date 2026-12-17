package io.github.ianfengris.mcclient.setting;

import com.google.gson.JsonElement;
import com.google.gson.JsonPrimitive;

/** A number picked with a slider, from {@code min} to {@code max} in steps of {@code step}. */
public final class NumberSetting extends Setting {
    public final double min;
    public final double max;
    public final double step;
    public double value;
    private final double initial;

    public NumberSetting(String id, double value, double min, double max, double step) {
        super(id);
        this.min = min;
        this.max = max;
        this.step = step;
        this.value = value;
        this.initial = value;
    }

    /** Rounds to the nearest step and keeps the value inside the allowed range. */
    public void set(double wanted) {
        double stepped = min + Math.round((wanted - min) / step) * step;
        value = Math.max(min, Math.min(max, stepped));
    }

    public void reset() {
        value = initial;
    }

    /** The value as the slider shows it: without decimals when the step is a whole number. */
    public String text() {
        return step == Math.rint(step) ? String.valueOf(Math.round(value)) : String.format("%.2f", value);
    }

    @Override
    public JsonElement save() {
        return new JsonPrimitive(value);
    }

    @Override
    public void load(JsonElement json) {
        set(json.getAsDouble());
    }
}
