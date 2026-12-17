package io.github.ianfengris.mcclient.feature.waypoints;

import com.mojang.blaze3d.platform.InputConstants;
import io.github.ianfengris.mcclient.Platform;
import io.github.ianfengris.mcclient.module.Module;
import io.github.ianfengris.mcclient.setting.KeySetting;
import java.lang.ref.WeakReference;
import java.util.ArrayList;
import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.client.server.IntegratedServer;
import net.minecraft.core.BlockPos;
import net.minecraft.network.chat.Component;
import net.minecraft.world.level.storage.LevelResource;

/** Saved places of the current world or server: added with a key, shown as labels and on the minimap. */
public final class Waypoints extends Module {
    private static final KeySetting ADD_KEY = new KeySetting("addKey", InputConstants.KEY_B);
    private static final KeySetting LIST_KEY = new KeySetting("listKey", InputConstants.KEY_N);
    private static final int[] COLORS = {0xFFFF5555, 0xFF55FF55, 0xFF5599FF, 0xFFFFFF55, 0xFFFF55FF, 0xFF55FFFF};
    public static final Waypoints MODULE = new Waypoints();

    /** The waypoints of all dimensions of this world, or null while they are being loaded. */
    private List<Waypoint> all;
    private final List<Waypoint> here = new ArrayList<>();
    private String key;
    private String dimension = "";
    private WeakReference<ClientLevel> level = new WeakReference<>(null);
    private boolean addWasDown;
    private boolean listWasDown;

    private Waypoints() {
        super("waypoints", ADD_KEY, LIST_KEY);
    }

    /** The waypoints of the dimension the player is in. */
    public List<Waypoint> here() {
        return here;
    }

    @Override
    public void tick(Minecraft client) {
        if (client.level == null || client.player == null) {
            return;
        }
        if (level.get() != client.level) {
            enter(client, client.level);
        }
        boolean add = Platform.isKeyDown(ADD_KEY.key);
        boolean list = Platform.isKeyDown(LIST_KEY.key);
        if (Platform.screen() == null && all != null) {
            if (add && !addWasDown) {
                Waypoint waypoint = add(client.player.blockPosition());
                Game.message(Component.translatable("mcclient.waypoints.added", waypoint.name,
                        Platform.keyName(LIST_KEY.key)));
            } else if (list && !listWasDown) {
                Platform.setScreen(new WaypointScreen());
            }
        }
        addWasDown = add;
        listWasDown = list;
        updateLabels(client.player.blockPosition());
    }

    private void enter(Minecraft client, ClientLevel entered) {
        level = new WeakReference<>(entered);
        dimension = Game.dimension(entered);
        String wanted = worldKey(client);
        if (wanted.equals(key)) {
            refresh();
            return;
        }
        key = wanted;
        all = null;
        here.clear();
        WaypointStore.load(wanted, loaded -> {
            if (wanted.equals(key)) {
                all = loaded;
                refresh();
            }
        });
    }

    private static String worldKey(Minecraft client) {
        IntegratedServer server = client.getSingleplayerServer();
        ServerData remote = client.getCurrentServer();
        String name = server != null
                ? "world_" + server.getWorldPath(LevelResource.ROOT).toAbsolutePath().normalize().getFileName()
                : "server_" + (remote != null ? remote.ip : "unknown");
        return name.replaceAll("[\\\\/:*?\"<>|\\x00-\\x1f]", "_");
    }

    /** Rebuilds the list of the current dimension. */
    private void refresh() {
        here.clear();
        if (all != null) {
            for (Waypoint waypoint : all) {
                if (waypoint.dimension.equals(dimension)) {
                    here.add(waypoint);
                }
            }
        }
    }

    boolean loaded() {
        return all != null;
    }

    Waypoint add(BlockPos pos) {
        int number = all.size() + 1;
        Waypoint waypoint = new Waypoint("Waypoint " + number, pos.getX(), pos.getY(), pos.getZ(), dimension,
                COLORS[(number - 1) % COLORS.length]);
        all.add(waypoint);
        refresh();
        save();
        return waypoint;
    }

    void remove(Waypoint waypoint) {
        all.remove(waypoint);
        refresh();
        save();
    }

    void save() {
        if (all != null) {
            WaypointStore.save(key, all);
        }
    }

    private void updateLabels(BlockPos player) {
        for (int i = 0; i < here.size(); i++) {
            Waypoint waypoint = here.get(i);
            double dx = waypoint.x - player.getX();
            double dy = waypoint.y - player.getY();
            double dz = waypoint.z - player.getZ();
            int distance = (int) Math.sqrt(dx * dx + dy * dy + dz * dz);
            if (distance != waypoint.distance) {
                waypoint.distance = distance;
                waypoint.label = waypoint.name + " (" + distance + " m)";
            }
        }
    }
}
