# gui

The mod's own screens: the Right-Shift menu (`ModuleGridScreen`), a module's settings
(`ModuleSettingsScreen`) and their base `ModScreen`. No vanilla buttons.

| Path | Contents |
|---|---|
| `theme/Theme.java` | The colours, read from `config/mcclient-theme.json` when a screen opens |
| `widget/` | One widget per file, all built on `StyledWidget`; `Canvas` does the drawing |

## Styling a new screen

1. Extend `ModScreen`. In `init()` call `layoutPanel(width, contentHeight)` first, then place widgets
   inside `panelX`/`panelY` with `addRenderableWidget`. That gives the dimmed background, panel and title.
2. Draw labels and other non-widgets in `drawContent` (call `super` first).
3. Use `StyledButton`, `ToggleSwitch`, `StyledSlider`, `KeyField`. Take every colour from `Theme`.
4. Do not create objects while drawing: build and trim texts in `init()` (`Canvas.fit`).

On a screen of the game (like the disconnect screen) call `Theme.reload()` before adding widgets.

## A new widget

Extend `StyledWidget` and implement `draw`, plus `pressAt`, `dragTo` and `key` as needed. It takes care of
the differences between Minecraft versions; only `Canvas`, `StyledWidget` and `ModScreen` contain them.

## Theme file

```json
{"style": "night", "colors": {"surface": "#0d2147", "accent": "#4aa8ec"}}
```

Colours: `background`, `surface`, `card`, `card-hover`, `text`, `muted`, `accent`, `accent-text`, `hi`,
`danger`, each `#rrggbb`. Anything missing or invalid keeps the Night value. `style` is not read.
