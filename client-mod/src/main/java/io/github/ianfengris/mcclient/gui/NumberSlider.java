package io.github.ianfengris.mcclient.gui;

import io.github.ianfengris.mcclient.setting.NumberSetting;
import net.minecraft.client.gui.components.AbstractSliderButton;
import net.minecraft.network.chat.Component;

final class NumberSlider extends AbstractSliderButton {
    private final Component name;
    private final NumberSetting setting;

    NumberSlider(int x, int y, int width, Component name, NumberSetting setting) {
        super(x, y, width, 20, Component.empty(), (setting.value - setting.min) / (setting.max - setting.min));
        this.name = name;
        this.setting = setting;
        updateMessage();
    }

    @Override
    protected void updateMessage() {
        setMessage(name.copy().append(": " + setting.text()));
    }

    @Override
    protected void applyValue() {
        setting.set(setting.min + value * (setting.max - setting.min));
    }
}
