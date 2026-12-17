package io.github.ianfengris.mcclient.config;

import com.google.gson.GsonBuilder;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import io.github.ianfengris.mcclient.gui.MenuKey;
import io.github.ianfengris.mcclient.module.Module;
import io.github.ianfengris.mcclient.module.Modules;
import io.github.ianfengris.mcclient.setting.Setting;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import net.fabricmc.loader.api.FabricLoader;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/** Reads and writes {@code config/mcclient.json} in the game folder of the instance. */
public final class Config {
    private static final Logger LOGGER = LoggerFactory.getLogger("mcclient");

    private Config() {
    }

    private static Path file() {
        return FabricLoader.getInstance().getConfigDir().resolve("mcclient.json");
    }

    /** A missing or broken file leaves the defaults in place. */
    public static void load() {
        if (!Files.exists(file())) {
            return;
        }
        try {
            JsonObject root = JsonParser.parseString(Files.readString(file())).getAsJsonObject();
            load(MenuKey.SETTING, root.get(MenuKey.SETTING.id));
            for (Module module : Modules.ALL) {
                if (root.get(module.id) instanceof JsonObject saved) {
                    module.enabled = saved.has("enabled") && saved.get("enabled").getAsBoolean();
                    module.settings.forEach(setting -> load(setting, saved.get(setting.id)));
                }
            }
        } catch (IOException | RuntimeException error) {
            LOGGER.warn("Could not read {}", file(), error);
        }
    }

    private static void load(Setting setting, JsonElement saved) {
        if (saved != null) {
            setting.load(saved);
        }
    }

    public static void save() {
        JsonObject root = new JsonObject();
        root.add(MenuKey.SETTING.id, MenuKey.SETTING.save());
        for (Module module : Modules.ALL) {
            JsonObject saved = new JsonObject();
            saved.addProperty("enabled", module.enabled);
            module.settings.forEach(setting -> saved.add(setting.id, setting.save()));
            root.add(module.id, saved);
        }
        try {
            Files.createDirectories(file().getParent());
            Path temporary = file().resolveSibling("mcclient.json.tmp");
            Files.writeString(temporary, new GsonBuilder().setPrettyPrinting().create().toJson(root));
            Files.move(temporary, file(), StandardCopyOption.REPLACE_EXISTING);
        } catch (IOException error) {
            LOGGER.warn("Could not save {}", file(), error);
        }
    }
}
