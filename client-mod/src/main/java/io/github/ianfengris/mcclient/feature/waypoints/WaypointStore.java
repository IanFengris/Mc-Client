package io.github.ianfengris.mcclient.feature.waypoints;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.Consumer;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.Minecraft;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/** {@code config/mcclient/waypoints/<world or server>.json}, read and written off the render thread. */
final class WaypointStore {
    private static final Logger LOGGER = LoggerFactory.getLogger("mcclient");
    private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();
    // One thread, so a load never overtakes the save before it.
    private static final ExecutorService IO = Executors.newSingleThreadExecutor(task -> {
        Thread thread = new Thread(task, "mcclient-waypoints");
        thread.setDaemon(true);
        return thread;
    });

    private WaypointStore() {
    }

    private static Path file(String key) {
        return FabricLoader.getInstance().getConfigDir().resolve("mcclient/waypoints/" + key + ".json");
    }

    /** Hands the list to {@code done} on the render thread. */
    static void load(String key, Consumer<List<Waypoint>> done) {
        IO.execute(() -> {
            List<Waypoint> waypoints = read(file(key));
            Minecraft.getInstance().execute(() -> done.accept(waypoints));
        });
    }

    private static List<Waypoint> read(Path file) {
        List<Waypoint> waypoints = new ArrayList<>();
        if (!Files.exists(file)) {
            return waypoints;
        }
        try {
            for (Waypoint waypoint : GSON.fromJson(Files.readString(file), Waypoint[].class)) {
                if (waypoint != null && waypoint.name != null && waypoint.dimension != null) {
                    waypoints.add(waypoint);
                }
            }
        } catch (IOException | RuntimeException error) {
            LOGGER.warn("Could not read {}, keeping a copy as .broken", file, error);
            try {
                Files.copy(file, file.resolveSibling(file.getFileName() + ".broken"), StandardCopyOption.REPLACE_EXISTING);
            } catch (IOException copyError) {
                LOGGER.warn("Could not copy {}", file, copyError);
            }
        }
        return waypoints;
    }

    static void save(String key, List<Waypoint> waypoints) {
        // Serialised here, so the thread never sees a list that is being edited.
        String json = GSON.toJson(waypoints);
        IO.execute(() -> {
            Path file = file(key);
            try {
                Files.createDirectories(file.getParent());
                Path temporary = file.resolveSibling(file.getFileName() + ".tmp");
                Files.writeString(temporary, json);
                Files.move(temporary, file, StandardCopyOption.REPLACE_EXISTING);
            } catch (IOException error) {
                LOGGER.warn("Could not save {}", file, error);
            }
        });
    }
}
