package io.github.ianfengris.mcclient.module;

import io.github.ianfengris.mcclient.feature.minimap.Minimap;
import io.github.ianfengris.mcclient.feature.waypoints.Waypoints;
import java.util.List;

/** Every module, in the order the menu shows them. Add one line per feature. */
public final class Modules {
    public static final List<Module> ALL = List.of(
            Minimap.MODULE,
            Waypoints.MODULE
    );

    private Modules() {
    }
}
