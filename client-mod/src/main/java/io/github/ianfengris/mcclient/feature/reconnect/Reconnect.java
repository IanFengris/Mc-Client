package io.github.ianfengris.mcclient.feature.reconnect;

import io.github.ianfengris.mcclient.Platform;
import io.github.ianfengris.mcclient.gui.theme.Theme;
import io.github.ianfengris.mcclient.gui.widget.StyledButton;
import io.github.ianfengris.mcclient.module.Module;
import io.github.ianfengris.mcclient.setting.BoolSetting;
import io.github.ianfengris.mcclient.setting.NumberSetting;
import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.ConnectScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.client.multiplayer.resolver.ServerAddress;
import net.minecraft.network.chat.Component;

/** Remembers the last server and offers to join it again on the disconnected screen. */
public final class Reconnect {
    private static final BoolSetting AUTO = new BoolSetting("auto", false);
    private static final NumberSetting DELAY = new NumberSetting("delay", 5, 1, 60, 1);
    public static final Module MODULE = new Module("reconnect", AUTO, DELAY) {
        @Override
        public void tick(Minecraft client) {
            watchServer(client);
            countDown();
        }
    };

    private static final int TICKS_PER_SECOND = 20;
    private static final int BUTTON_WIDTH = 200;
    private static ServerAddress address;
    private static ServerData server;
    /** The disconnected screen that is counting down, or null. */
    private static Screen countingScreen;
    private static Screen serverList;
    private static StyledButton reconnectButton;
    private static StyledButton cancelButton;
    private static int ticksLeft;

    private Reconnect() {
    }

    public static void remember(ServerAddress newAddress, ServerData newServer) {
        address = newAddress;
        server = newServer;
    }

    /** The buttons for a new disconnected screen; none when there is no server to go back to. */
    public static List<StyledButton> buttons(Screen screen, Screen parent) {
        if (server == null) {
            return List.of();
        }
        Theme.reload();
        StyledButton reconnect = new StyledButton(0, 0, BUTTON_WIDTH, label(), true, () -> connect(parent));
        if (!AUTO.value) {
            return List.of(reconnect);
        }
        countingScreen = screen;
        serverList = parent;
        reconnectButton = reconnect;
        cancelButton = new StyledButton(0, 0, BUTTON_WIDTH, Component.translatable("mcclient.reconnect.cancel"), false,
                Reconnect::stopCounting);
        ticksLeft = (int) DELAY.value * TICKS_PER_SECOND;
        reconnect.setMessage(countdownLabel());
        return List.of(reconnect, cancelButton);
    }

    /** Covers servers joined while the module was off, and forgets the server in singleplayer and Realms. */
    private static void watchServer(Minecraft client) {
        if (client.level == null) {
            return;
        }
        ServerData current = client.getCurrentServer();
        if (current == null || current.isRealm()) {
            remember(null, null);
        } else if (current != server) {
            remember(ServerAddress.parseString(current.ip), current);
        }
    }

    private static void countDown() {
        if (countingScreen == null) {
            return;
        }
        if (Platform.screen() != countingScreen) {
            stopCounting();
        } else if (--ticksLeft <= 0) {
            connect(serverList);
        } else if (ticksLeft % TICKS_PER_SECOND == 0) {
            reconnectButton.setMessage(countdownLabel());
        }
    }

    private static void stopCounting() {
        countingScreen = null;
        reconnectButton.setMessage(label());
        cancelButton.active = false;
    }

    private static void connect(Screen parent) {
        countingScreen = null;
        ConnectScreen.startConnecting(parent, Minecraft.getInstance(), address, server, false, null);
    }

    private static Component label() {
        return Component.translatable("mcclient.reconnect.button");
    }

    private static Component countdownLabel() {
        return Component.translatable("mcclient.reconnect.countdown", ticksLeft / TICKS_PER_SECOND);
    }
}
