package io.github.ianfengris.mcclient.module;

import io.github.ianfengris.mcclient.feature.reconnect.Reconnect;
import io.github.ianfengris.mcclient.feature.zoom.Zoom;
import java.util.List;

/** Every module, in the order the menu shows them. Add one line per feature. */
public final class Modules {
    public static final List<Module> ALL = List.of(
            Zoom.MODULE,
            Reconnect.MODULE
    );

    private Modules() {
    }
}
