package io.github.ianfengris.mcclient.gui.theme;

import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import net.fabricmc.loader.api.FabricLoader;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/**
 * The colours of the mod's screens as ARGB ints. The launcher writes them to {@code config/mcclient-theme.json};
 * every colour that is missing there keeps the value of the Night palette.
 */
public record Theme(int background, int surface, int card, int cardHover, int text, int muted, int accent,
        int accentText, int hi, int danger) {
    private static final Logger LOGGER = LoggerFactory.getLogger("mcclient");
    private static final String FILE_NAME = "mcclient-theme.json";
    private static final int OPAQUE = 0xFF000000;
    public static final int WHITE = 0xFFFFFFFF;
    /** Accents brighter than this (0 to 255) get dark text. */
    private static final int LIGHT_ACCENT = 160;
    private static final int DARK_TEXT = 0x0D1F3C;
    private static final Theme NIGHT = from(new JsonObject());
    private static Theme current = NIGHT;

    /** The theme read by the last {@link #reload()}. */
    public static Theme current() {
        return current;
    }

    /** Reads the file again. Called when one of the mod's screens opens, never while drawing. */
    public static void reload() {
        Path file = FabricLoader.getInstance().getConfigDir().resolve(FILE_NAME);
        current = NIGHT;
        if (!Files.exists(file)) {
            return;
        }
        try {
            JsonObject root = JsonParser.parseString(Files.readString(file)).getAsJsonObject();
            current = from(root.getAsJsonObject("colors"));
        } catch (IOException | RuntimeException error) {
            LOGGER.warn("Could not read {}, using the default colours", file, error);
        }
    }

    /** The colour with another opacity, from 0 (invisible) to 255. */
    public static int alpha(int color, int alpha) {
        return color & 0xFFFFFF | alpha << 24;
    }

    /** Blends two colours, opacity included: 0 gives {@code from}, 1 gives {@code to}. */
    public static int mix(int from, int to, float amount) {
        int result = 0;
        for (int shift = 0; shift < 32; shift += 8) {
            int start = from >>> shift & 0xFF;
            int end = to >>> shift & 0xFF;
            result |= Math.round(start + (end - start) * amount) << shift;
        }
        return result;
    }

    private static Theme from(JsonObject colors) {
        int accent = color(colors, "accent", 0x4AA8EC);
        return new Theme(
                color(colors, "background", 0x07142D),
                color(colors, "surface", 0x0D2147),
                color(colors, "card", 0x143061),
                color(colors, "card-hover", 0x1E4078),
                color(colors, "text", 0xE6F3FF),
                color(colors, "muted", 0x8FB3D9),
                accent,
                color(colors, "accent-text", readableOn(accent)),
                color(colors, "hi", 0x8FD8FF),
                color(colors, "danger", 0xFF6B7A));
    }

    /** White or dark text, whichever is easier to read on this colour. */
    private static int readableOn(int color) {
        int brightness = (299 * (color >> 16 & 0xFF) + 587 * (color >> 8 & 0xFF) + 114 * (color & 0xFF)) / 1000;
        return brightness > LIGHT_ACCENT ? DARK_TEXT : WHITE & 0xFFFFFF;
    }

    /** Reads {@code "#rrggbb"}; anything else gives the fallback. */
    private static int color(JsonObject colors, String name, int fallback) {
        JsonElement value = colors.get(name);
        if (value != null && value.isJsonPrimitive() && value.getAsString().matches("#[0-9a-fA-F]{6}")) {
            return OPAQUE | Integer.parseInt(value.getAsString().substring(1), 16);
        }
        return OPAQUE | fallback;
    }
}
