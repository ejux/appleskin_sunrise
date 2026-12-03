<div align="center">

# AppleSkin for Sunrise

[![Sunrise](https://img.shields.io/badge/Sunrise-26.3-2cc4d6?style=flat-square)](https://playsunrise.net)
[![Minecraft](https://img.shields.io/badge/Minecraft-Java%2026.3-62b47a?style=flat-square)](https://www.minecraft.net)
[![Rust](https://img.shields.io/badge/Rust-native%20mod-dea584?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Version](https://img.shields.io/badge/version-1.2.0-2cc4d6?style=flat-square)](CHANGELOG.md)
[![Tests](https://img.shields.io/badge/tests-41%20passing-2ea043?style=flat-square)](#quality)
[![Sunrise compatibility](https://github.com/ejux/appleskin_sunrise/actions/workflows/sunrise-compat.yml/badge.svg)](https://github.com/ejux/appleskin_sunrise/actions/workflows/sunrise-compat.yml)
[![License](https://img.shields.io/badge/license-Unlicense-blue?style=flat-square)](LICENSE)
[![AI-assisted](https://img.shields.io/badge/AI--assisted-8b5cf6?style=flat-square)](#ai-disclosure)

**See the food values Minecraft hides: saturation, exhaustion, held-food previews, estimated health, and tooltips.**

[Quick start](#quick-start) | [Features](#features) | [Settings](#settings) | [Quality](#quality) | [Development](docs/DEVELOPING.md) | [Contributors](#contributors)

</div>

AppleSkin for Sunrise is a **native Rust mod** for [Sunrise](https://playsunrise.net), the Minecraft Java Edition 26.3 client written in Rust. [ejux](https://github.com/ejux) ported it to Sunrise from [Xileon-exe's AppleSkin Horizon port](https://github.com/Xileon-exe/appleskin_horizon), which is itself a port of [squeek502's AppleSkin](https://github.com/squeek502/AppleSkin).

Minecraft keeps saturation and exhaustion in the background: the hunger bar shows food, but not the hidden buffer that decides how quickly you regenerate, or what a meal is really worth. AppleSkin for Sunrise puts those numbers back on screen, using the game's own food data so data-pack and modded food work too.

Nothing leaves your computer and nothing is written to your world.

## Quick start

### Install from a release (recommended)

1. Download **[appleskin.smod](https://github.com/ejux/appleskin_sunrise/releases/latest/download/appleskin.smod)** (direct link).
2. Put it in your Sunrise profile's `sunrise-native-mods` folder.
3. Enable **AppleSkin** in the launcher's **Mods** page if it is not already on.
4. Press **Play**.

The `.smod` is a source package: the launcher compiles it against your game build the first time it starts, so there is nothing else to configure.

> **Discover note:** the `appleskin` entry currently in the launcher's Discover page is a
> different port. This repository installs from its GitHub release; a separate Discover listing
> would need a new registry entry.

## Quality

- **41 unit tests, all passing.** They cover the food maths, the health estimate, component parsing, the HUD estimate, icon offsets and shaking.
- `cargo sunrise-mod check` passes against Sunrise nightly `9425651` (Minecraft Java 26.3).
- **22 language files**, so the settings read in the player's language.
- Optional on both sides: vanilla servers work, and clients without the mod still join.
- No `unsafe` code; the crate denies it.
- Small: one Rust source file and no third-party runtime dependencies beyond the game's API.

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

## Build from source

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

### Tests

```sh
cargo test
```

The 41 unit tests need no game and no host. They cover the Java `Random` replay, the
estimated-health loop, food component parsing (including harmful and Regeneration effects), icon
offsets and shaking, the vanilla-server estimate, and the saturation/exhaustion display choice.

```text
src/lib.rs                           hooks, HUD drawing, tooltips, server sync, tests
assets/appleskin/atlases/icons.json  Sunrise GUI atlas definition
assets/appleskin/textures/gui/       HUD sheet and tooltip saturation icons
assets/appleskin/lang/               settings translations
page.toml, page/                     launcher Discover listing and screenshots
sunrise-mod.toml                     Sunrise mod manifest
Cargo.toml                           Rust crate and pinned SDK build
```

## Contributors

- **[ejux](https://github.com/ejux)** — ported this Sunrise version from Xileon-exe's Horizon port; implementation, packaging and documentation.
- **[Xileon-exe](https://github.com/Xileon-exe)** — the AppleSkin Horizon port this project is ported from.
- **[squeek502](https://github.com/squeek502)** and contributors — original AppleSkin.

See [`CONTRIBUTORS.md`](CONTRIBUTORS.md), [`CONTRIBUTING.md`](CONTRIBUTING.md), and the repository's [contributors graph](https://github.com/ejux/appleskin_sunrise/graphs/contributors).

## AI disclosure

<p align="center">
  <a href="#ai-disclosure">
    <img alt="AI-assisted" src="https://img.shields.io/badge/AI--assisted-8b5cf6?style=for-the-badge&logo=openai&logoColor=white">
  </a>
</p>

**This port was developed with the assistance of an AI coding agent.**

The agent helped map the Horizon API to Sunrise's native mod API, implement the port, add and run
the unit tests, build and check the package, and write the documentation. The code is compiled
against the pinned Sunrise build and covered by 41 unit tests.

AI-assisted projects are not for everyone. If you prefer mods made without AI involvement, this
project is not for you — and that is a perfectly reasonable preference. The disclosure is here so
you can decide before you install, not after.

## Credits

- **Original AppleSkin:** [squeek502](https://github.com/squeek502) and contributors — [squeek502/AppleSkin](https://github.com/squeek502/AppleSkin), released under **The Unlicense**.
- **Horizon port this project is ported from:** [Xileon-exe](https://github.com/Xileon-exe) — [Xileon-exe/appleskin_horizon](https://github.com/Xileon-exe/appleskin_horizon).
- **Sunrise port:** [ejux](https://github.com/ejux) — ported to Sunrise from Xileon-exe's Horizon port.

See [`NOTICE.md`](NOTICE.md) for the full attribution.

## License

**The Unlicense** — public domain. See [`LICENSE`](LICENSE).

Not affiliated with or endorsed by Mojang Studios, Microsoft, squeek502, Xileon-exe, or the Sunrise team. Minecraft assets are not included; you bring your own copy of the game.
