# Developing AppleSkin for Sunrise

This document covers building, testing and the choices behind the Sunrise native mod.

## Requirements

- A Sunrise installation with native mod support.
- The `cargo-sunrise-mod` tool of the build the mod is pinned to, which also provides the pinned
  Rust toolchain and the SDK for that build.
- The SDK build listed in `Cargo.toml` and `sunrise-mod.toml`.

The project does not vendor Sunrise, Minecraft, or the SDK. `cargo sunrise-mod` fetches the pinned
SDK into `.sunrise/sdk/` when it first runs.

## The tool

Each Sunrise build ships its own `cargo-sunrise-mod`, and the packages it makes carry a uses list
whose schema the build's own tool writes. Take the tool from the SDK release of the build you
pin, so the package stays readable by the builds that come after it:

```sh
pinned=$(sed -n 's/^sunrise = "\(.*\)"$/\1/p' sunrise-mod.toml)
base="https://github.com/sunrise-org/sunrise/releases/download/sdk-$pinned"
curl -fsSL -O "$base/tool-x86_64-unknown-linux-gnu.tar.xz"
curl -fsSL -O "$base/SHA256SUMS"
grep 'tool-x86_64-unknown-linux-gnu.tar.xz$' SHA256SUMS | sha256sum -c -
tar -xJf tool-x86_64-unknown-linux-gnu.tar.xz
```

Put the tool on your `PATH` as `cargo-sunrise-mod`, in `~/.cargo/bin` for example. The launcher's
own copy under `~/.sunrise/bin` matches the game build it installed.

A package made with a newer tool than the player's game reads is refused with *"its package was
made with a newer tool than this game uses"*. That is the tool's uses-list schema, not the mod's
API: the game reads the list to decide whether the mod fits.

## Build

```sh
cargo sunrise-mod build
```

`build` writes `target/sunrise-mod/appleskin.smod` and `target/sunrise-mod/appleskin.page.tar`.

For a development loop without packaging:

```sh
cargo sunrise-mod run --resources <prepared-resources> -- --world AppleSkinTest
```

`run` builds the mod and starts the game with it. The resources folder is the prepared 26.3 tree
created by the launcher or `sunrise-prepare`.

## Check and test

```sh
cargo sunrise-mod check
cargo test
```

`check` validates the package the same way the registry does. `cargo test` runs the 50 unit tests:
the Java `Random` replay, the estimated-health loop, food component parsing (including harmful
and Regeneration effects), icon offsets and shaking, the vanilla-server estimate, the display
choice, the food state payload and the events other mods hear. They need no running game and no
host.

## Repin after a Sunrise update

```sh
cargo sunrise-mod pin
```

The command moves the SDK pin to the current Nightly (or to a build named on the command line),
reports API changes, and refuses a changed injection target unless it is accepted explicitly.
Re-test the HUD and tooltip paths after a repin: the mod relies on the status rows' layer ids and
the food component names, which can change with the game.

The daily CI job checks the mod against the newest build the registry knows, and opens an issue
when that build breaks it. When it does, pin to that build, fix what the report lists, and close
the issue.

## Architecture

The crate is five modules, each with one job:

1. **`rules.rs`** — the rules that need no game: what a food item gives (`food_from_tags`), what
   the health estimate is (`estimated_health`), where the HUD icons sit (`offsets`), and what the
   estimate says on a server without the mod (`advance_track`). Every rule here is a pure function
   of its arguments, so each is tested on its own.
2. **`sync.rs`** — the food state the server sends and what the client works out without it: the
   `appleskin:food_sync` payload, the client's estimate, and the choice between the server's value
   and the estimate.
3. **`hud.rs`** — the overlays. Each is a HUD layer of its own, anchored to the vanilla row it
   belongs to: `appleskin:health_height` and `appleskin:food_height` sit below the health and
   food rows and note where those rows draw, and `appleskin:health_restored` and
   `appleskin:food_overlay` sit above them and draw the overlays.
4. **`tooltip.rs`** — the food values in a tooltip: a typed tooltip component, so the tooltip lays
   the rows out with the rest of its content.
5. **`events.rs`** — the events other mods can hear from this one.

`src/lib.rs` holds the mod itself: the settings, the hooks, the payload channel, the debug entry
and the wiring between the modules.

Settings are declared once in `register` and translated by the files under
`assets/appleskin/lang/`.

## Porting notes

The Horizon version uses `register_runtime_sprites` to push PNG bytes into the GUI atlas. Sunrise
has no equivalent hook; instead this port:

- ships the icons as normal textures under `assets/appleskin/textures/gui/`,
- declares an atlas in `assets/appleskin/atlases/icons.json`,
- registers that atlas with `register_texture_atlases`,
- draws sprites by the GUI-atlas name Sunrise assigns to the registered atlas.

The transformed sprite names are the reason for the constants at the top of `src/hud.rs`:

```text
appleskin:gui/atlases/icons/appleskin/gui/icons
appleskin:gui/atlases/icons/appleskin/gui/saturation_gain_0
```

If the atlas id or definition changes, update both the atlas JSON and those constants together.

Other porting differences:

- the entry-point attribute is `#[mod_api::sunrise_mod]`;
- the crate is `sunrise-mod-api` (library name `mod_api`);
- the manifest is `sunrise-mod.toml` with a `[native]` table instead of `horizon-mod.toml`;
- `uses.json` is generated by the build and is not committed.

## Where the overlays sit

The status rows are vanilla HUD layers: `minecraft:player_health` for the hearts and
`minecraft:food_level` for the food icons. A layer registered below one of them sees the row's
height before the row draws, so the row's top edge is the screen's bottom edge less that height.
`ClientHost::gui_status_heights` gives both columns' heights as they stand when the layer runs.

Reading the height is what keeps the overlays on the right row when another mod adds a row, or
moves one: the mod does not assume vanilla's 39 pixels, and it does not read the HUD's own draw
calls, so it keeps working when another mod replaces the hearts.

## Validation checklist

Before publishing a change, check:

- [ ] `cargo sunrise-mod check` passes.
- [ ] `cargo test` passes.
- [ ] The mod loads with no atlas or sprite errors in `logs/latest.log`.
- [ ] Survival: saturation outlines and exhaustion strip render over the hunger bar.
- [ ] Holding food shows the hunger, saturation and estimated-health previews.
- [ ] Off-hand food works when the setting is enabled.
- [ ] Food tooltips show both rows, with and without `SHIFT`.
- [ ] F3 shows hunger, saturation and exhaustion.
- [ ] Creative and spectator players do not get survival overlays.
- [ ] Riding a mount with hearts hides the food overlays.
- [ ] A server without the mod still connects and shows estimated values.
- [ ] A server with the mod sends exact values to clients.
- [ ] Another mod that moves the status rows leaves the overlays on their rows.

## Known limitations

- The mod is compiled against one Sunrise build. A game update needs a repin and a new build.
- The port keeps the original AppleSkin behaviour and settings; it does not add a custom config
  screen beyond Sunrise's mod settings page.
- The overlays draw the vanilla rows' own icons; a mod that replaces the food icons entirely (with
  a different style) leaves the overlays drawn over the new icons.

## Credits and licence

See [`NOTICE.md`](../NOTICE.md) and [`README.md`](../README.md). The project is released under
**The Unlicense**.
