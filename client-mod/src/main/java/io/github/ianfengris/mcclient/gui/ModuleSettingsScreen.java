package io.github.ianfengris.mcclient.gui;

import io.github.ianfengris.mcclient.module.Module;
import io.github.ianfengris.mcclient.setting.BoolSetting;
import io.github.ianfengris.mcclient.setting.KeySetting;
import io.github.ianfengris.mcclient.setting.NumberSetting;
import io.github.ianfengris.mcclient.setting.Setting;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.CommonComponents;
import net.minecraft.network.chat.Component;

/** The settings of one module in two columns: toggles, sliders and key buttons. */
final class ModuleSettingsScreen extends ModScreen {
    private static final int WIDGET_WIDTH = 150;
    private static final int GAP = 8;
    private final Module module;

    ModuleSettingsScreen(Module module, Screen parent) {
        super(module.name(), parent);
        this.module = module;
    }

    @Override
    protected void init() {
        addTitle();
        for (int i = 0; i < module.settings.size(); i++) {
            int x = width / 2 - WIDGET_WIDTH - GAP / 2 + i % 2 * (WIDGET_WIDTH + GAP);
            add(module.settings.get(i), x, 36 + i / 2 * 24);
        }
        addDoneButton();
        if (module.hasResetButton()) {
            addRenderableWidget(Button.builder(Component.translatable("mcclient.settings.reset"), button -> reset())
                    .bounds(width / 2 + 79, height - 28, 75, 20)
                    .build());
        }
    }

    private void reset() {
        for (Setting setting : module.settings) {
            if (setting instanceof NumberSetting number) {
                number.reset();
            }
        }
        rebuildWidgets();
    }

    private void add(Setting setting, int x, int y) {
        Component name = setting.name(module.id);
        if (setting instanceof BoolSetting toggle) {
            addRenderableWidget(Button.builder(toggleLabel(name, toggle), button -> {
                toggle.value = !toggle.value;
                button.setMessage(toggleLabel(name, toggle));
            }).bounds(x, y, WIDGET_WIDTH, 20).build());
        } else if (setting instanceof NumberSetting number) {
            addRenderableWidget(new NumberSlider(x, y, WIDGET_WIDTH, name, number));
        } else if (setting instanceof KeySetting key) {
            addRenderableWidget(keyButton(name, key, x, y, WIDGET_WIDTH));
        }
    }

    private static Component toggleLabel(Component name, BoolSetting setting) {
        return name.copy().append(": ").append(setting.value ? CommonComponents.OPTION_ON : CommonComponents.OPTION_OFF);
    }
}
