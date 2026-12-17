package io.github.ianfengris.mcclient.gui;

import com.mojang.blaze3d.platform.InputConstants;
import io.github.ianfengris.mcclient.Platform;
import io.github.ianfengris.mcclient.config.Config;
import io.github.ianfengris.mcclient.setting.KeySetting;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.components.StringWidget;
import net.minecraft.client.gui.screens.Screen;
//? if >=1.21.9 {
import net.minecraft.client.input.KeyEvent;
//?}
import net.minecraft.network.chat.CommonComponents;
import net.minecraft.network.chat.Component;

/** Base of the menu screens. Uses only vanilla widgets, so it looks right on every version. */
abstract class ModScreen extends Screen {
    private final Screen parent;
    /** The key setting waiting for the player to press its new key, or null. */
    private KeySetting capturing;

    ModScreen(Component title, Screen parent) {
        super(title);
        this.parent = parent;
    }

    void addTitle() {
        int textWidth = font.width(title);
        addRenderableWidget(new StringWidget((width - textWidth) / 2, 16, textWidth, 9, title, font));
    }

    void addDoneButton() {
        addRenderableWidget(Button.builder(CommonComponents.GUI_DONE, button -> onClose())
                .bounds(width / 2 - 75, height - 28, 150, 20)
                .build());
    }

    Button keyButton(Component label, KeySetting setting, int x, int y, int buttonWidth) {
        Component value = capturing == setting ? Component.literal("> ? <") : Platform.keyName(setting.key);
        return Button.builder(label.copy().append(": ").append(value), button -> {
            capturing = setting;
            rebuildWidgets();
        }).bounds(x, y, buttonWidth, 20).build();
    }

    /** @return true when the key was used to set a new binding */
    boolean handleKey(int key) {
        if (capturing == null) {
            return false;
        }
        if (key != InputConstants.KEY_ESCAPE) {
            capturing.key = key;
            MenuKey.consume();
        }
        capturing = null;
        rebuildWidgets();
        return true;
    }

    @Override
    //? if >=1.21.9 {
    public boolean keyPressed(KeyEvent event) {
        return handleKey(event.key()) || super.keyPressed(event);
    }
    //?} else {
    /*public boolean keyPressed(int key, int scanCode, int modifiers) {
        return handleKey(key) || super.keyPressed(key, scanCode, modifiers);
    }
    *///?}

    @Override
    public void onClose() {
        Config.save();
        Platform.setScreen(parent);
    }
}
