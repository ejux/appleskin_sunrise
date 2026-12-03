<div align="center">

<img src="icon.png" width="96" alt="AppleSkin icon">

# AppleSkin for Sunrise

[![Sunrise](https://img.shields.io/badge/Sunrise-26.3-2cc4d6?style=flat-square)](https://playsunrise.net)
[![Minecraft](https://img.shields.io/badge/Minecraft-Java%2026.3-62b47a?style=flat-square)](https://www.minecraft.net)
[![Rust](https://img.shields.io/badge/Rust-native%20mod-dea584?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Version](https://img.shields.io/badge/version-1.3.0-2cc4d6?style=flat-square)](CHANGELOG.md)
[![Tests](https://img.shields.io/badge/tests-50%20passing-2ea043?style=flat-square)](#tests-and-quality)
[![Sunrise compatibility](https://github.com/ejux/appleskin_sunrise/actions/workflows/sunrise-compat.yml/badge.svg)](https://github.com/ejux/appleskin_sunrise/actions/workflows/sunrise-compat.yml)
[![License](https://img.shields.io/badge/license-Unlicense-blue?style=flat-square)](LICENSE)
[![AI-assisted](https://img.shields.io/badge/AI--assisted-8b5cf6?style=flat-square)](#ai-disclosure)

**Saturation, exhaustion, held-food previews, estimated health and food tooltips for the Sunrise client.**

[What it is](#what-it-is) | [What it shows](#what-it-shows) | [Why this port](#why-this-port) | [Install](#install) | [Settings](#settings) | [Multiplayer](#multiplayer) | [Development](#development) | [Contributors](#contributors) | [AI disclosure](#ai-disclosure)

</div>

## What it is

AppleSkin for Sunrise is a **native Rust mod** for [Sunrise](https://playsunrise.net), the Minecraft: Java Edition 26.3 client written in Rust. It is a port of [AppleSkin](https://github.com/squeek502/AppleSkin) by squeek502, by way of [Xileon-exe's Horizon port](https://github.com/Xileon-exe/appleskin_horizon).

Minecraft shows your hunger. It hides **saturation**, the buffer that decides how quickly you regenerate, and **exhaustion**, the hidden counter that drains saturation. The mod puts both on screen and shows what the food in your hand is really worth. It reads the game's own food data, so food changed by a data pack or another mod is handled too.

It writes nothing to your world.

**Short version:** download [`appleskin.smod`](https://github.com/ejux/appleskin_sunrise/releases/latest/download/appleskin.smod), put it in your Sunrise profile's `sunrise-native-mods` folder, enable **AppleSkin** on the launcher's **Mods** page, press **Play**. [Full steps](#install).

## What it shows

### On the HUD

<img src="docs/images/hud.png" alt="AppleSkin HUD overlays" width="100%">

- **Saturation** as golden outlines over the hunger icons it covers.
- **Held food** as a pulsing preview of the hunger and saturation the food in your hand would restore.
- **Estimated health** as hearts over the health bar when you are hurt, using the game's own regeneration rules.
- **Exhaustion** as a strip under the food bar.
- **Off-hand food** when the main hand is empty and the food is in the off hand.
- **Vanilla animation matching**, so the overlays shake with the game's own icons.

### In tooltips

<p align="center"><img src="docs/images/tooltip.png" alt="AppleSkin food tooltip" width="420"></p>

Every food item can show its hunger and saturation as icon rows. The values are read from the stack's own `minecraft:food` and `minecraft:consumable` components, not a hard-coded table, so food added or changed by a data pack or another mod is handled too.

Choose **always show** or **show while holding `SHIFT`** in the settings. The rows are a tooltip component, so the tooltip lays them out with the rest of its content.

### On the debug screen

<p align="center"><img src="docs/images/debug.png" alt="AppleSkin F3 food line" width="640"></p>

The F3 screen gains a compact `hunger, sat, exh` line. When a value is estimated, it is marked with `~`.

## Why this port

- **Exact values when the server has the mod.** With AppleSkin on both sides, the server sends your exact saturation and exhaustion, plus the regeneration rules the health estimate needs. On other servers the mod estimates from what the game sends, and the debug line marks those values with `~`.
- **Built to share the HUD.** Each overlay is its own HUD layer, anchored to the vanilla status row it belongs to. It reads that row's height from the game, so if another mod moves the hunger or health bar, the overlay moves with it.
- **Tooltips that behave like tooltips.** The food rows are laid out by the tooltip itself, alongside the item's other lines.
- **22 language files.** The settings read in the player's language.
- **Tested.** 50 unit tests and a passing mod check against the pinned Sunrise build. The tests need no game and no host.
- **Optional on both sides.** Vanilla servers work, and clients without the mod still join.
- **Small.** One Rust crate, no third-party runtime dependencies beyond the game's API, and `unsafe` code is denied at the crate root.
- **Watched daily.** CI checks the mod against the newest Sunrise build every day and opens an issue when a new build breaks it.

## Install

1. Download **[appleskin.smod](https://github.com/ejux/appleskin_sunrise/releases/latest/download/appleskin.smod)**.
2. Put it in your Sunrise profile's `sunrise-native-mods` folder.
3. Enable **AppleSkin** on the launcher's **Mods** page if it is not already on.
4. Press **Play**.

The `.smod` is a source package: the launcher compiles it against your game build the first time it starts. There is nothing else to configure.

> **The mod needs a Sunrise build from 22 November 2026 onwards.** That is when the game gained the HUD layers and the tooltip components the mod draws with. The launcher refuses an older build with *"its package was made with a newer tool than this game uses"*. Pick a newer build on the launcher's Nightly or Dev channel and the mod installs.

## Settings

Open **Options → Mods → AppleSkin** in game. All toggles are on by default, and the flash alpha starts at `0.65`.

| Setting | Default | What it does |
| --- | --- | --- |
| Show food values in tooltip | On | Shows food values while `SHIFT` is held. |
| Always show food values in tooltip | On | Shows food values without holding `SHIFT`. |
| Show saturation overlay | On | Draws saturation over the hunger bar. |
| Show hunger restored from held food | On | Previews the hunger the held food would restore. |
| Show overlays for food in off-hand | On | Allows the preview when the food is in the off hand. |
| Show exhaustion underlay | On | Draws the exhaustion strip under the hunger bar. |
| Show estimated health overlay | On | Shows the health the held food could restore. |
| Animate HUD icons to match Minecraft | On | Makes the overlays shake with the vanilla icons. |
| Show food values in Debug Screen | On | Adds the food line to F3. |
| Max alpha of flashing HUD icons | `0.65` | How visible the pulsing held-food preview is. |

## Multiplayer

The mod is optional on both sides.

| Server | Client | Result |
| --- | --- | --- |
| Vanilla | With AppleSkin | Connects normally; saturation and exhaustion are estimated, and the debug line marks them with `~`. |
| With AppleSkin | With AppleSkin | Exact saturation, exhaustion and regeneration rules are sent to the client. |
| With AppleSkin | Without AppleSkin | Clients ignore the optional message and still join. |

## Development

### Build from source

```sh
cargo sunrise-mod build
```

This writes `target/sunrise-mod/appleskin.smod`. See [Install](#install) for where to put it.

After a Sunrise update, repin the project to the current Nightly:

```sh
cargo sunrise-mod pin
```

### Tests and quality

```sh
cargo test
cargo sunrise-mod check
```

The **50 unit tests** need no game and no host. They cover the food maths, the health estimate, the Java `Random` replay, the icon offsets and shake, the unsynced estimate, the tooltip payload and the public events.

`cargo sunrise-mod check` passes against the pinned build `814d486a73389a36d02a4e5b1e04e43edd13a439` (Sunrise `dev-2026-12-02-814d486`). The pin lives in `Cargo.toml` and `sunrise-mod.toml`.

### Project layout

```text
src/rules.rs     pure rules: food maths, health estimate, icon offsets, shake
src/sync.rs      the server and client food state
src/hud.rs       the HUD overlays
src/tooltip.rs   the tooltip component
src/events.rs    the events other mods can hear
src/lib.rs       the mod, its settings and its hooks
```

Other files:

```text
assets/appleskin/atlases/icons.json  Sunrise GUI atlas definition
assets/appleskin/textures/gui/       HUD sheet and tooltip saturation icons
assets/appleskin/lang/               settings translations (22 files)
page.toml, page/                     launcher Discover listing and screenshots
sunrise-mod.toml                     Sunrise mod manifest
Cargo.toml                           Rust crate and pinned SDK build
```

Build, test and porting notes are in [`docs/DEVELOPING.md`](docs/DEVELOPING.md).

### Other mods can integrate

Two client events let another mod work with AppleSkin:

- `appleskin:food_values` lets a listener change the hunger and saturation the HUD shows for the held food.
- `appleskin:hud_overlay` lets a listener hide one overlay for a tick.

```rust
use mod_appleskin::events::FoodValuesEvent;

#[subscribe]
fn double_food(&self, _: &mut dyn mod_api::ClientHost, event: &mut FoodValuesEvent) {
    event.modified_saturation *= 2.0;
}
```

Both are posted once per client tick for the food the local player holds. See [`src/events.rs`](src/events.rs).

### Staying current with Sunrise

[`.github/workflows/sunrise-compat.yml`](.github/workflows/sunrise-compat.yml) checks the mod against the newest Sunrise build every day. When a new build breaks the mod, the workflow opens an issue; when it builds again, the issue is closed.

## Contributors

- **[ejux](https://github.com/ejux)**: ported this Sunrise version from Xileon-exe's Horizon port; implementation, packaging and documentation.
- **[Xileon-exe](https://github.com/Xileon-exe)**: the AppleSkin Horizon port this project is ported from.
- **[squeek502](https://github.com/squeek502)** and contributors: the original AppleSkin.

See [`CONTRIBUTORS.md`](CONTRIBUTORS.md), [`CONTRIBUTING.md`](CONTRIBUTING.md), and the repository's [contributors graph](https://github.com/ejux/appleskin_sunrise/graphs/contributors).

## AI disclosure

<p align="center">
  <a href="#ai-disclosure">
    <img alt="AI-assisted" src="https://img.shields.io/badge/AI--assisted-8b5cf6?style=for-the-badge&logo=openai&logoColor=white">
  </a>
</p>

**This port was developed with the assistance of an AI coding agent.**

The agent helped map the Horizon API to Sunrise's native mod API, implement the port, add and run the unit tests, build and check the package, and write the documentation. The code is compiled against the pinned Sunrise build and covered by 50 unit tests.

AI-assisted projects are not for everyone. If you prefer mods made without AI involvement, this project is not for you, and that is a perfectly reasonable preference. The disclosure is here so you can decide before you install, not after.

## Credits

- **Original AppleSkin:** [squeek502](https://github.com/squeek502) and contributors, [squeek502/AppleSkin](https://github.com/squeek502/AppleSkin), released under **The Unlicense**.
- **Horizon port this project is ported from:** [Xileon-exe](https://github.com/Xileon-exe), [Xileon-exe/appleskin_horizon](https://github.com/Xileon-exe/appleskin_horizon).
- **Sunrise port:** [ejux](https://github.com/ejux), ported to Sunrise from Xileon-exe's Horizon port.

See [`NOTICE.md`](NOTICE.md) for the full attribution.

## Licence

**The Unlicense** (public domain). See [`LICENSE`](LICENSE).

Not affiliated with or endorsed by Mojang Studios, Microsoft, squeek502, Xileon-exe, or the Sunrise team. Minecraft assets are not included; you bring your own copy of the game.
