package io.github.ianfengris.mcclient.gui.widget;

import io.github.ianfengris.mcclient.gui.theme.Theme;
import java.util.function.Consumer;
import net.minecraft.network.chat.CommonComponents;
import net.minecraft.network.chat.Component;

/** A pill with a knob that slides to the right and turns accent coloured when on. */
public final class ToggleSwitch extends StyledWidget {
    public static final int WIDTH = 24;
    public static final int HEIGHT = 12;
    private static final int KNOB = 8;
    private final Component name;
    private final Consumer<Boolean> onChange;
    private final Ease slide;
    private boolean on;

    /** @param name read out by the narrator together with On or Off */
    public ToggleSwitch(int x, int y, Component name, boolean on, Consumer<Boolean> onChange) {
        super(x, y, WIDTH, HEIGHT, name);
        this.name = name;
        this.on = on;
        this.onChange = onChange;
        this.slide = new Ease(on);
        updateNarration();
    }

    @Override
    void draw(Canvas canvas, Theme theme, float highlight) {
        float position = slide.update(on);
        int off = Theme.mix(theme.background(), theme.muted(), 0.25f + 0.15f * highlight);
        int lit = Theme.mix(theme.accent(), theme.accentText(), 0.15f * highlight);
        canvas.rounded(getX(), getY(), width, height, Theme.mix(off, lit, position));
        drawFocus(canvas, theme);
        int knobX = getX() + 2 + Math.round(position * (width - KNOB - 4));
        canvas.rounded(knobX, getY() + 2, KNOB, KNOB, Theme.mix(theme.text(), theme.accentText(), position));
    }

    @Override
    void pressAt(double mouseX) {
        toggle();
    }

    @Override
    boolean key(int key) {
        if (!isActivationKey(key)) {
            return false;
        }
        playClick();
        toggle();
        return true;
    }

    private void toggle() {
        on = !on;
        updateNarration();
        onChange.accept(on);
    }

    private void updateNarration() {
        setMessage(name.copy().append(": ").append(on ? CommonComponents.OPTION_ON : CommonComponents.OPTION_OFF));
    }
}
