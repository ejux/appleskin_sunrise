<div align="center">

# AppleSkin for Sunrise

[![Sunrise](https://img.shields.io/badge/Sunrise-26.3-2cc4d6?style=flat-square)](https://playsunrise.net)
[![Minecraft](https://img.shields.io/badge/Minecraft-Java%2026.3-62b47a?style=flat-square)](https://www.minecraft.net)
[![Rust](https://img.shields.io/badge/Rust-native%20mod-dea584?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-Unlicense-blue?style=flat-square)](LICENSE)
[![AI-assisted](https://img.shields.io/badge/AI-assisted-8b5cf6?style=flat-square)](#ai-disclosure)

**See the food values Minecraft hides: saturation, exhaustion, held-food previews, estimated health, and tooltips.**

[Install](#install) | [Features](#features) | [Settings](#settings) | [Development](docs/DEVELOPING.md) | [Contributors](#contributors)

</div>

AppleSkin for Sunrise is a **native Rust mod** for [Sunrise](https://playsunrise.net), the Minecraft Java Edition 26.3 client written in Rust. It is a port of [Xileon-exe's AppleSkin Horizon port](https://github.com/Xileon-exe/appleskin_horizon), which is itself a port of [squeek502's AppleSkin](https://github.com/squeek502/AppleSkin).

Minecraft keeps saturation and exhaustion in the background: the hunger bar shows food, but not the hidden buffer that decides how quickly you regenerate, or what a meal is really worth. AppleSkin for Sunrise puts those numbers back on screen, using the game's own food data so data-pack and modded food work too.

Nothing leaves your computer and nothing is written to your world.

## Features

### Saturation and held-food previews on the HUD

<img src="docs/images/hud.png" alt="AppleSkin HUD overlays" width="100%">

- **Saturation** is drawn as AppleSkin's golden outlines over the hunger icons that saturation covers.
- **Held-food previews** pulse over the bar and show the hunger and saturation the food in your hand would restore.
- **Off-hand support** works when the main hand is empty and the food is in the off hand.
- **Exhaustion** is drawn as a progress strip under the hunger bar, so you can see what is driving saturation loss and regeneration.
- **Vanilla animation matching** makes the overlays shake with the game's own low-health and low-saturation animations.

### Food values in tooltips

<p align="center"><img src="docs/images/tooltip.png" alt="AppleSkin food tooltip" width="420"></p>

Every food item can show its hunger and saturation values as icon rows, read from the stack's own `minecraft:food` and `minecraft:consumable` components. The values come from the item, not a hard-coded table, so food added or changed by a data pack or another mod is handled too.

Choose **always show** or **show while holding `SHIFT`** in the settings.

### Food stats on the F3 screen

<p align="center"><img src="docs/images/debug.png" alt="AppleSkin F3 food line" width="640"></p>

The debug screen gains a compact food line with the current hunger, saturation and exhaustion, including the `~` marker when a value is estimated on a server without the mod.

### Estimated health

When you are hurt and holding food, the hearts that the food could restore are previewed on the health bar. The estimate uses the game's regeneration rules, not just the food's hunger value.

## Install

### Use a release build

1. Download `appleskin.smod` from [Releases](https://github.com/ejux/appleskin_sunrise/releases/latest).
2. Put it in your Sunrise profile's `sunrise-native-mods` folder.
3. Enable **AppleSkin** in the launcher's **Mods** page if it is not already on.
4. Press **Play**. The launcher compiles the native mod against the exact game build you are running.

### Build from source

```sh
cargo sunrise-mod build
```

The package is written to `target/sunrise-mod/appleskin.smod`. Install that file as above.

After a Sunrise update, repin the project to the new build:

```sh
cargo sunrise-mod update
```

## Settings

Open **Options → Mods → AppleSkin** in game.

| Setting | Default | What it does |
| --- | --- | --- |
| Show food values in tooltip | On | Shows food values while `SHIFT` is held. |
| Always show food values in tooltip | On | Shows food values without holding `SHIFT`. |
| Show saturation overlay | On | Draws saturation over the hunger bar. |
| Show hunger restored from held food | On | Previews the hunger the held food would restore. |
| Show overlays for food in off-hand | On | Allows the preview when the food is in the off hand. |
| Show exhaustion underlay | On | Draws the exhaustion strip under the hunger bar. |
| Show estimated health overlay | On | Shows the health the held food could restore. |
| Animate HUD icons to match Minecraft | On | Matches vanilla's HUD shake animations. |
| Show food values in Debug Screen | On | Adds the food line to F3. |
| Max alpha of flashing HUD icons | `0.65` | How visible the pulsing held-food preview is. |

## Multiplayer

The mod is optional on both sides:

| Server | Client | Result |
| --- | --- | --- |
| Vanilla | With AppleSkin | Connects normally; saturation and exhaustion are estimated from the values the game sends. |
| With AppleSkin | With AppleSkin | Exact exhaustion, saturation and regeneration rules are sent to the client. |
| With AppleSkin | Without AppleSkin | Clients ignore the optional message and still join. |

## Development

Build, test, and porting notes are in [`docs/DEVELOPING.md`](docs/DEVELOPING.md).

```text
src/lib.rs                           hooks, HUD drawing, tooltips, server sync
assets/appleskin/atlases/icons.json  Sunrise GUI atlas definition
assets/appleskin/textures/gui/       HUD sheet and tooltip saturation icons
assets/appleskin/lang/               settings translations
sunrise-mod.toml                     Sunrise mod manifest
Cargo.toml                           Rust crate and pinned SDK build
```

## Contributors

- **[ejux](https://github.com/ejux)** — Sunrise port, implementation, packaging and documentation.
- **[Xileon-exe](https://github.com/Xileon-exe)** — original Horizon port this project is ported from.
- **[squeek502](https://github.com/squeek502)** and contributors — original AppleSkin.

See [`CONTRIBUTORS.md`](CONTRIBUTORS.md), [`CONTRIBUTING.md`](CONTRIBUTING.md), and the repository's [contributors graph](https://github.com/ejux/appleskin_sunrise/graphs/contributors).

## AI disclosure

> [!NOTE]
> **This port was developed with the assistance of an AI coding agent.**
>
> The agent helped map the Horizon API to Sunrise's native mod API, implement the port, build the package, and write the documentation. The result was compiled against the pinned Sunrise build and checked in game.
>
> AI-assisted projects are not for everyone. If you prefer mods made without AI involvement, this project may not be for you.

## Credits

- **Original AppleSkin:** [squeek502](https://github.com/squeek502) and contributors — [squeek502/AppleSkin](https://github.com/squeek502/AppleSkin), released under **The Unlicense**.
- **Horizon port this project is ported from:** [Xileon-exe](https://github.com/Xileon-exe) — [Xileon-exe/appleskin_horizon](https://github.com/Xileon-exe/appleskin_horizon).
- **Sunrise port:** [ejux](https://github.com/ejux).

See [`NOTICE.md`](NOTICE.md) for the full attribution.

## License

**The Unlicense** — public domain. See [`LICENSE`](LICENSE).

Not affiliated with or endorsed by Mojang Studios, Microsoft, squeek502, Xileon-exe, or the Sunrise team. Minecraft assets are not included; you bring your own copy of the game.
