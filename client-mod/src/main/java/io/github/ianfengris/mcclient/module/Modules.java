package io.github.ianfengris.mcclient.module;

import io.github.ianfengris.mcclient.feature.itemphysics.ItemPhysics;
import io.github.ianfengris.mcclient.feature.minimap.Minimap;
import io.github.ianfengris.mcclient.feature.ownnametag.OwnNameTag;
import io.github.ianfengris.mcclient.feature.particles.Particles;
import io.github.ianfengris.mcclient.feature.reconnect.Reconnect;
import io.github.ianfengris.mcclient.feature.viewmodel.ViewModel;
import io.github.ianfengris.mcclient.feature.waypoints.Waypoints;
import io.github.ianfengris.mcclient.feature.zoom.Zoom;
import java.util.List;

/** Every module, in the order the menu shows them. Add one line per feature. */
public final class Modules {
    public static final List<Module> ALL = List.of(
            ItemPhysics.MODULE,
            Particles.MODULE,
            OwnNameTag.MODULE,
            ViewModel.MODULE,
            Minimap.MODULE,
            Waypoints.MODULE,
            Zoom.MODULE,
            Reconnect.MODULE
    );

    private Modules() {
    }
}
