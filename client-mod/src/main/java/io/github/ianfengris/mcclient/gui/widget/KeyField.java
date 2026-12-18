package io.github.ianfengris.mcclient.gui.widget;

import io.github.ianfengris.mcclient.Platform;
import io.github.ianfengris.mcclient.gui.theme.Theme;
import io.github.ianfengris.mcclient.setting.KeySetting;
import java.util.function.Consumer;
import net.minecraft.network.chat.Component;

/** Shows the key of a setting. Pressing it waits for a new key, which the screen passes to {@link #assign}. */
public final class KeyField extends StyledWidget {
    private static final Component WAITING = Component.literal("> ? <");
    private final Component name;
    private final KeySetting setting;
    private final Consumer<KeyField> onCapture;
    private Component shown;

    /** @param onCapture told when the field starts waiting for a key */
    public KeyField(int x, int y, int width, Component name, KeySetting setting, Consumer<KeyField> onCapture) {
        super(x, y, width, 14, name);
        this.name = name;
        this.setting = setting;
        this.onCapture = onCapture;
        show(Platform.keyName(setting.key));
    }

    /** Stores the pressed key, or keeps the old one when {@code key} is null (Escape). */
    public void assign(Integer key) {
        if (key != null) {
            setting.key = key;
        }
        show(Platform.keyName(setting.key));
    }

    @Override
    void draw(Canvas canvas, Theme theme, float highlight) {
        canvas.rounded(getX(), getY(), width, height, Theme.mix(theme.card(), theme.cardHover(), highlight));
        canvas.outline(getX(), getY(), width, height,
                shown == WAITING ? theme.accent() : Theme.alpha(theme.hi(), 0x40));
        drawFocus(canvas, theme);
        canvas.text(shown, getX() + (width - Canvas.font().width(shown)) / 2, getY() + 3, theme.text());
    }

    @Override
    void pressAt(double mouseX) {
        show(WAITING);
        onCapture.accept(this);
    }

    @Override
    boolean key(int key) {
        if (!isActivationKey(key)) {
            return false;
        }
        playClick();
        pressAt(0);
        return true;
    }

    private void show(Component value) {
        shown = value;
        setMessage(name.copy().append(": ").append(value));
    }
}
