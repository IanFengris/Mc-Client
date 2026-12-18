package io.github.ianfengris.mcclient.gui.widget;

import io.github.ianfengris.mcclient.gui.theme.Theme;
import net.minecraft.network.chat.Component;

/** A rounded button. Primary buttons get the glossy accent gradient, the others are quiet. */
public final class StyledButton extends StyledWidget {
    public static final int HEIGHT = 20;
    private static final float BRIGHTEN = 0.18f;
    private final Runnable onPress;
    private final boolean primary;
    /** Drawn instead of the message, which is then only read out by the narrator. Null for text buttons. */
    private String glyph;

    /** A text button, {@link #HEIGHT} pixels high. */
    public StyledButton(int x, int y, int width, Component message, boolean primary, Runnable onPress) {
        super(x, y, width, HEIGHT, message);
        this.primary = primary;
        this.onPress = onPress;
    }

    /** A small square button that shows one symbol. */
    public static StyledButton icon(int x, int y, int size, String glyph, Component description, Runnable onPress) {
        StyledButton button = new StyledButton(x, y, size, description, false, onPress);
        button.height = size;
        button.glyph = glyph;
        return button;
    }

    @Override
    void draw(Canvas canvas, Theme theme, float highlight) {
        if (primary && active) {
            int accent = Theme.mix(theme.accent(), theme.accentText(), highlight * BRIGHTEN);
            canvas.gradient(getX(), getY(), width, height,
                    Theme.mix(accent, theme.accentText(), 0.25f), Theme.mix(accent, theme.background(), 0.25f));
        } else {
            canvas.rounded(getX(), getY(), width, height, Theme.mix(theme.card(), theme.cardHover(), highlight));
            canvas.outline(getX(), getY(), width, height, Theme.alpha(theme.hi(), 0x40));
        }
        drawFocus(canvas, theme);
        int color = !active ? theme.muted() : primary ? theme.accentText() : theme.text();
        int textY = getY() + (height - 8) / 2;
        if (glyph == null) {
            canvas.text(getMessage(), getX() + (width - Canvas.font().width(getMessage())) / 2, textY, color);
        } else {
            canvas.text(glyph, getX() + (width - Canvas.font().width(glyph) + 1) / 2, textY, color);
        }
    }

    @Override
    void pressAt(double mouseX) {
        onPress.run();
    }

    @Override
    boolean key(int key) {
        if (!isActivationKey(key)) {
            return false;
        }
        playClick();
        onPress.run();
        return true;
    }
}
