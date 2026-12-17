package io.github.ianfengris.mcclient.feature.waypoints;

import io.github.ianfengris.mcclient.Platform;
import java.util.List;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.components.EditBox;
import net.minecraft.client.gui.components.StringWidget;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.CommonComponents;
import net.minecraft.network.chat.Component;

/** Lists the waypoints of the current dimension: rename, show or hide, delete. */
final class WaypointScreen extends Screen {
    private static final int ROW = 24;
    private int page;

    WaypointScreen() {
        super(Component.translatable("mcclient.waypoints"));
    }

    @Override
    protected void init() {
        List<Waypoint> waypoints = Waypoints.MODULE.here();
        int perPage = Math.max(1, (height - 80) / ROW);
        int pages = Math.max(1, (waypoints.size() + perPage - 1) / perPage);
        page = Math.min(page, pages - 1);
        int left = width / 2 - 170;
        label(title, width / 2 - font.width(title) / 2, 16, font.width(title));
        if (waypoints.isEmpty()) {
            Component empty = Component.translatable("mcclient.waypoints.empty");
            label(empty, width / 2 - font.width(empty) / 2, 46, font.width(empty));
        }
        for (int i = page * perPage; i < Math.min(waypoints.size(), (page + 1) * perPage); i++) {
            row(waypoints.get(i), left, 36 + (i % perPage) * ROW);
        }

        int bottom = height - 28;
        addRenderableWidget(Button.builder(Component.literal("<"), button -> turn(-1))
                .bounds(left, bottom, 20, 20).build()).active = page > 0;
        addRenderableWidget(Button.builder(Component.literal(">"), button -> turn(1))
                .bounds(left + 24, bottom, 20, 20).build()).active = page < pages - 1;
        addRenderableWidget(Button.builder(Component.translatable("mcclient.waypoints.add"), button -> {
            if (minecraft.player != null && Waypoints.MODULE.loaded()) {
                Waypoints.MODULE.add(minecraft.player.blockPosition());
                // Jumps to the last page; init() limits it.
                page = Integer.MAX_VALUE;
                rebuildWidgets();
            }
        }).bounds(width / 2 - 105, bottom, 100, 20).build());
        addRenderableWidget(Button.builder(CommonComponents.GUI_DONE, button -> onClose())
                .bounds(width / 2 + 5, bottom, 100, 20).build());
    }

    private void row(Waypoint waypoint, int left, int y) {
        EditBox name = new EditBox(font, left, y, 120, 20, Component.translatable("mcclient.waypoints.name"));
        name.setMaxLength(40);
        name.setValue(waypoint.name);
        name.setResponder(value -> {
            waypoint.name = value;
            // Makes the next tick rebuild the label.
            waypoint.distance = -1;
        });
        addRenderableWidget(name);
        label(Component.literal(waypoint.x + " " + waypoint.y + " " + waypoint.z), left + 126, y + 6, 100);
        addRenderableWidget(Button.builder(visibility(waypoint), button -> {
            waypoint.visible = !waypoint.visible;
            button.setMessage(visibility(waypoint));
            Waypoints.MODULE.save();
        }).bounds(left + 230, y, 40, 20).build());
        addRenderableWidget(Button.builder(Component.translatable("mcclient.waypoints.delete"), button -> {
            Waypoints.MODULE.remove(waypoint);
            rebuildWidgets();
        }).bounds(left + 274, y, 66, 20).build());
    }

    private void label(Component text, int x, int y, int textWidth) {
        addRenderableWidget(new StringWidget(x, y, textWidth, 9, text, font));
    }

    private static Component visibility(Waypoint waypoint) {
        return waypoint.visible ? CommonComponents.OPTION_ON : CommonComponents.OPTION_OFF;
    }

    private void turn(int by) {
        page += by;
        rebuildWidgets();
    }

    @Override
    public void onClose() {
        Waypoints.MODULE.save();
        Platform.setScreen(null);
    }
}
