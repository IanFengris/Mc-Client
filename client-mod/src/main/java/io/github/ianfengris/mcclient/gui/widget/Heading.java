package io.github.ianfengris.mcclient.gui.widget;

import java.util.Locale;
import net.minecraft.network.chat.Component;

/** An uppercase title with wide letter spacing, centred. */
public final class Heading {
    private static final int SPACING = 2;
    private final String[] letters;
    private final int[] offsets;
    private final int width;

    /** Splits the text up front, so drawing it creates nothing. */
    public Heading(Component title) {
        letters = title.getString().toUpperCase(Locale.ROOT).codePoints()
                .mapToObj(Character::toString)
                .toArray(String[]::new);
        offsets = new int[letters.length];
        int x = 0;
        for (int i = 0; i < letters.length; i++) {
            offsets[i] = x;
            x += Canvas.font().width(letters[i]) + SPACING;
        }
        width = x - SPACING;
    }

    /** Draws the title centred on {@code centerX}. */
    public void draw(Canvas canvas, int centerX, int y, int color) {
        for (int i = 0; i < letters.length; i++) {
            canvas.text(letters[i], centerX - width / 2 + offsets[i], y, color);
        }
    }
}
