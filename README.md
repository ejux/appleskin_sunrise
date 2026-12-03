<div align="center">

# AppleSkin for Sunrise

[![Sunrise](https://img.shields.io/badge/Sunrise-26.3-2cc4d6?style=flat-square)](https://playsunrise.net)
[![Minecraft](https://img.shields.io/badge/Minecraft-Java%2026.3-62b47a?style=flat-square)](https://www.minecraft.net)
[![Rust](https://img.shields.io/badge/Rust-native%20mod-dea584?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-Unlicense-blue?style=flat-square)](LICENSE)
[![AI-assisted](https://img.shields.io/badge/AI-assisted-8b5cf6?style=flat-square)](#ai-disclosure)

**See the food values Minecraft hides: saturation, exhaustion, held-food previews, estimated health, and tooltips.**

</div>

AppleSkin for Sunrise is a **native Rust mod** for [Sunrise](https://playsunrise.net), the Minecraft Java Edition 26.3 client written in Rust. It is a port of [Xileon-exe's AppleSkin Horizon port](https://github.com/Xileon-exe/appleskin_horizon), which is itself a port of [squeek502's AppleSkin](https://github.com/squeek502/AppleSkin).

The mod reads the game's own food data, so it also works with food added or changed by data packs and other mods. Nothing leaves your computer and nothing is written to your world.

## Features

- **Saturation overlay** — AppleSkin's golden outlines show the saturation hidden behind the hunger bar.
- **Exhaustion underlay** — a strip under the hunger bar shows the exhaustion that drives saturation and regeneration.
- **Held-food preview** — while you hold food, the hunger, saturation and estimated health it would restore pulse over the HUD.
- **Off-hand support** — the preview also works when the food is in your off hand.
- **Food tooltips** — hunger and saturation values appear in an item's tooltip, either always or while holding `SHIFT`.
- **Estimated health** — hearts show how much health the held food could restore.
- **Debug screen** — the F3 screen shows hunger, saturation and exhaustion.
- **Multiplayer aware** — a server running the mod sends exact values to each client. On servers without it, the client estimates them from what the game sends.
- **Vanilla animation matching** — HUD icons shake with the game's own low-health and low-saturation animations.

## Requirements

- A Sunrise profile on **Minecraft Java Edition 26.3**.
- A launcher recent enough to support **native `.smod` mods**.

## Install

### From a built package

1. Build `appleskin.smod` (see below), or use a release build.
2. Put `appleskin.smod` in your Sunrise profile's `sunrise-native-mods` folder.
3. Enable the mod in the launcher's **Mods** page if it is not already on.
4. Press **Play**. The launcher compiles the native mod against the exact game build you are running.

### From source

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

- **Client only, on a vanilla server:** the client estimates saturation and exhaustion from the values the game exposes.
- **Server with the mod:** the server sends exact exhaustion and saturation, plus the two game rules the health estimate needs. Clients without the mod ignore the message and still join.
- **Client with the mod, server without it:** everything still works, using the estimated values.

## Development

Build, test, and porting notes are in [`docs/DEVELOPING.md`](docs/DEVELOPING.md).

Project layout:

```text
src/lib.rs                         the mod: hooks, HUD drawing, tooltips, sync
assets/appleskin/atlases/icons.json  Sunrise GUI atlas definition
assets/appleskin/textures/gui/       HUD sheet and tooltip saturation icons
assets/appleskin/lang/               settings translations
sunrise-mod.toml                     Sunrise mod manifest
Cargo.toml                           Rust crate and pinned SDK build
```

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
