package io.github.ianfengris.mcclient.gui;

import com.mojang.blaze3d.platform.InputConstants;
import io.github.ianfengris.mcclient.Platform;
import io.github.ianfengris.mcclient.setting.KeySetting;

/** Opens the menu when its key (Right Shift by default) is pressed while playing. */
public final class MenuKey {
    public static final KeySetting SETTING = new KeySetting("menuKey", InputConstants.KEY_RSHIFT);
    private static boolean wasDown;

    private MenuKey() {
    }

    public static void tick() {
        boolean down = Platform.isKeyDown(SETTING.key);
        if (down && !wasDown && Platform.screen() == null) {
            Platform.setScreen(new ModuleGridScreen());
        }
        wasDown = down;
    }

    /** Called when the key closed the menu, so the same press does not open it again. */
    static void consume() {
        wasDown = true;
    }
}
