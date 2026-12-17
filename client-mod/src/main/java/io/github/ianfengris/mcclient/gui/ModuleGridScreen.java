package io.github.ianfengris.mcclient.gui;

import io.github.ianfengris.mcclient.Platform;
import io.github.ianfengris.mcclient.module.Module;
import io.github.ianfengris.mcclient.module.Modules;
import net.minecraft.client.gui.components.Button;
import net.minecraft.network.chat.CommonComponents;
import net.minecraft.network.chat.Component;

/** The Right-Shift menu: one tile per module to switch it on or off, plus a button for its settings. */
public final class ModuleGridScreen extends ModScreen {
    private static final int COLUMNS = 3;
    private static final int TILE_WIDTH = 110;
    private static final int GEAR_WIDTH = 20;
    private static final int GAP = 6;

    public ModuleGridScreen() {
        super(Component.translatable("mcclient.menu.title"), null);
    }

    @Override
    protected void init() {
        addTitle();
        int cellWidth = TILE_WIDTH + GEAR_WIDTH + GAP;
        int left = (width - (COLUMNS * cellWidth - GAP)) / 2;
        for (int i = 0; i < Modules.ALL.size(); i++) {
            Module module = Modules.ALL.get(i);
            int x = left + i % COLUMNS * cellWidth;
            int y = 36 + i / COLUMNS * (20 + GAP);
            addRenderableWidget(Button.builder(tileLabel(module), button -> {
                module.enabled = !module.enabled;
                button.setMessage(tileLabel(module));
            }).bounds(x, y, TILE_WIDTH, 20).build());
            if (!module.settings.isEmpty()) {
                addRenderableWidget(Button.builder(Component.literal("⚙"),
                                button -> Platform.setScreen(new ModuleSettingsScreen(module, this)))
                        .bounds(x + TILE_WIDTH, y, GEAR_WIDTH, 20)
                        .build());
            }
        }
        addRenderableWidget(keyButton(Component.translatable("mcclient.menu.key"), MenuKey.SETTING,
                width / 2 - 75, height - 52, 150));
        addDoneButton();
    }

    private static Component tileLabel(Module module) {
        return module.name().copy().append(": ")
                .append(module.enabled ? CommonComponents.OPTION_ON : CommonComponents.OPTION_OFF);
    }

    @Override
    boolean handleKey(int key) {
        if (super.handleKey(key)) {
            return true;
        }
        if (key != MenuKey.SETTING.key) {
            return false;
        }
        MenuKey.consume();
        onClose();
        return true;
    }
}
