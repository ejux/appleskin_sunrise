//! AppleSkin for Sunrise: a native Rust mod for [Sunrise](https://playsunrise.net), the
//! Minecraft: Java Edition 26.3 client written in Rust.
//!
//! A port of [AppleSkin](https://github.com/squeek502/AppleSkin) by squeek502, following its
//! behaviour, through [Xileon-exe's Horizon port](https://github.com/Xileon-exe/appleskin_horizon).
//!
//! - the saturation, as AppleSkin's golden outlines over the food bar;
//! - the exhaustion, as its dithered strip under the food bar;
//! - what the food in the hand (the off hand when the main one holds nothing edible) would give:
//!   hunger, saturation, and the estimated health, pulsing like AppleSkin's flash;
//! - the same values in a food's tooltip, always or with SHIFT held;
//! - the three values on the F3 screen;
//! - the server's exhaustion, saturation and rules, sent to each client (vanilla keeps them to
//!   itself), as AppleSkin does.
//!
//! The mod is in five parts: [`rules`] holds the rules that need no game, [`sync`] the food state
//! the server sends, [`hud`] the overlays, [`tooltip`] the food values in a tooltip, and
//! [`events`] what other mods can hear from this one.

#![deny(unsafe_code)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use mod_api::{
    ClientHost, ClientTickPostEvent, DebugEntry, DebugGroup, Flow, GameRuleValue, Identifier,
    PayloadBytes, PlayerLoggedInEvent, PlayerLoggedOutEvent, RegisterClientTooltipComponentFactoriesEvent,
    RegisterDebugEntriesEvent, RegisterGuiLayersEvent, RegisterTextureAtlasesEvent,
    RenderTooltipGatherComponentsEvent, RegistrationContext, Registrar, ServerHost, ServerTickEvent,
    SettingKey, SettingSpec, TextureAtlasRegistration,
};

pub mod events;
pub mod hud;
pub mod rules;
pub mod sync;
pub mod tooltip;

/// The F3 entry's id: `<mod id>:<path>`.
const DEBUG_ID: &str = "appleskin:food_stats";

/// The settings' keys: AppleSkin's own options (`appleskin.json5`), in snake case.
pub const SHOW_FOOD_VALUES_IN_TOOLTIP: &str = "show_food_values_in_tooltip";
pub const SHOW_FOOD_VALUES_IN_TOOLTIP_ALWAYS: &str = "show_food_values_in_tooltip_always";
pub const SHOW_SATURATION_HUD_OVERLAY: &str = "show_saturation_hud_overlay";
pub const SHOW_FOOD_VALUES_HUD_OVERLAY: &str = "show_food_values_hud_overlay";
pub const SHOW_FOOD_VALUES_HUD_OVERLAY_WHEN_OFFHAND: &str = "show_food_values_hud_overlay_when_offhand";
pub const SHOW_FOOD_HEALTH_HUD_OVERLAY: &str = "show_food_health_hud_overlay";
pub const SHOW_FOOD_EXHAUSTION_HUD_UNDERLAY: &str = "show_food_exhaustion_hud_underlay";
pub const SHOW_FOOD_DEBUG_INFO: &str = "show_food_debug_info";
pub const SHOW_VANILLA_ANIMATIONS_OVERLAY: &str = "show_vanilla_animations_overlay";
pub const MAX_HUD_OVERLAY_FLASH_ALPHA: &str = "max_hud_overlay_flash_alpha";

/// The toggles the mod registers, with their defaults.
const TOGGLES: [(&str, bool); 9] = [
    (SHOW_FOOD_VALUES_IN_TOOLTIP, true),
    (SHOW_FOOD_VALUES_IN_TOOLTIP_ALWAYS, true),
    (SHOW_SATURATION_HUD_OVERLAY, true),
    (SHOW_FOOD_VALUES_HUD_OVERLAY, true),
    (SHOW_FOOD_VALUES_HUD_OVERLAY_WHEN_OFFHAND, true),
    (SHOW_FOOD_HEALTH_HUD_OVERLAY, true),
    (SHOW_FOOD_EXHAUSTION_HUD_UNDERLAY, true),
    (SHOW_FOOD_DEBUG_INFO, true),
    (SHOW_VANILLA_ANIMATIONS_OVERLAY, true),
];

/// The flash alpha's default.
const DEFAULT_FLASH_ALPHA: f64 = 0.65;

/// The settings the player picks, by their key.
static SETTINGS: Mutex<Option<HashMap<&'static str, SettingKey>>> = Mutex::new(None);

/// The setting `key` names, when the game knows it.
fn setting_key(key: &str) -> Option<SettingKey> {
    SETTINGS
        .lock()
        .ok()
        .and_then(|settings| settings.as_ref().and_then(|s| s.get(key)).copied())
}

/// A toggle's value, on when the game cannot say.
pub fn setting_on(host: &dyn ClientHost, name: &str) -> bool {
    let Some(key) = setting_key(name) else {
        return true;
    };
    match host.setting_bool(key) {
        Ok(value) => value,
        Err(_) => TOGGLES
            .iter()
            .find(|(key, _)| *key == name)
            .map_or(true, |(_, default)| *default),
    }
}

/// The flash alpha's value, as the setting has it.
pub fn flash_alpha_setting(host: &dyn ClientHost) -> f32 {
    let Some(key) = setting_key(MAX_HUD_OVERLAY_FLASH_ALPHA) else {
        return DEFAULT_FLASH_ALPHA as f32;
    };
    host.setting_f64(key).unwrap_or(DEFAULT_FLASH_ALPHA) as f32
}

/// Whether the client has a world: cleared on leaving it.
static IN_WORLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[derive(Default)]
struct Mod;

#[mod_api::sunrise_mod]
impl mod_api::Hooks for Mod {
    /// At start: the settings, and the channel the server's food state travels on.
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let mut keys: HashMap<&'static str, SettingKey> = HashMap::new();
        for (key, default) in TOGGLES {
            let label = format!("appleskin.setting.{key}");
            let tooltip = format!("appleskin.setting.{key}.tooltip");
            if let Ok(issued) = r.register_setting(
                SettingSpec::toggle(key, label, default).tooltip(tooltip),
            ) {
                keys.insert(key, issued);
            }
        }
        let label = format!("appleskin.setting.{MAX_HUD_OVERLAY_FLASH_ALPHA}");
        let tooltip = format!("appleskin.setting.{MAX_HUD_OVERLAY_FLASH_ALPHA}.tooltip");
        if let Ok(issued) = r.register_setting(
            SettingSpec::range(
                MAX_HUD_OVERLAY_FLASH_ALPHA,
                label,
                0.0,
                1.0,
                0.05,
                DEFAULT_FLASH_ALPHA,
            )
            .tooltip(tooltip),
        ) {
            keys.insert(MAX_HUD_OVERLAY_FLASH_ALPHA, issued);
        }
        if let Ok(mut settings) = SETTINGS.lock() {
            *settings = Some(keys);
        }

        // Optional, so a peer without the mod still joins.
        let mut payloads = r.payload_handlers();
        let mut view = payloads.registrar("1").optional();
        view.play_to_client(sync::payload_id(), Some(Arc::new(sync::FromServer)));
    }

    /// Before each atlas build: AppleSkin's icons, as GUI sprites of the mod.
    fn register_texture_atlases(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterTextureAtlasesEvent<'_>,
    ) {
        if let (Ok(atlas), Ok(definition)) = (
            Identifier::parse("appleskin:icons"),
            Identifier::parse("appleskin:icons"),
        ) {
            event.register(TextureAtlasRegistration { atlas, definition });
        }
    }

    /// At client start: the F3 entry.
    fn register_debug_entries(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterDebugEntriesEvent<'_>,
    ) {
        let Ok(group) = Identifier::parse(DEBUG_ID) else {
            return;
        };
        event.entries.push(
            DebugEntry::text(
                DEBUG_ID.to_string(),
                DebugGroup::Named(group),
                |host, lines| {
                    if !setting_on(host, SHOW_FOOD_DEBUG_INFO) {
                        return;
                    }
                    let Some(player) = host.local_player() else {
                        return;
                    };
                    let Some(food) = player.food(host) else {
                        return;
                    };
                    lines.push(format!(
                        "hunger: {}, sat: {}{}, exh: {}{:.2}/{}",
                        food.level,
                        if sync::estimated() { "~" } else { "" },
                        rules::up_to_two_decimals(sync::saturation_shown(food.saturation)),
                        if sync::estimated() { "~" } else { "" },
                        sync::exhaustion_shown(food.exhaustion),
                        rules::up_to_two_decimals(rules::MAX_EXHAUSTION),
                    ));
                },
            )
            .with_reduced_debug_info(false),
        );
    }

    /// At client start: the factory that draws the food rows of a tooltip.
    fn register_client_tooltip_component_factories(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterClientTooltipComponentFactoriesEvent<'_>,
    ) {
        tooltip::register_factories(event);
    }

    /// A food's tooltip: what it gives, as icons, always or with SHIFT held.
    fn render_tooltip_gather_components(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderTooltipGatherComponentsEvent<'_>,
    ) -> Flow {
        tooltip::gather_components(host, event);
        Flow::Continue
    }

    /// At client start: the HUD layers the overlays draw in.
    fn register_gui_layers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterGuiLayersEvent<'_>,
    ) {
        hud::register_layers(event);
    }

    /// Once a client tick: the held food, the events for the other mods, and the flash's wave.
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let Some(player) = host.local_player() else {
            // Out of a world: the next one starts with nothing from the last.
            if IN_WORLD.swap(false, std::sync::atomic::Ordering::Relaxed) {
                sync::clear();
                hud::set_held_food(None);
                hud::reset_flash();
            }
            return;
        };
        IN_WORLD.store(true, std::sync::atomic::Ordering::Relaxed);
        let Some(food) = player.food(&*host) else {
            return;
        };

        // Without the mod on the server, work the values out from what the game shows.
        if sync::estimated() {
            sync::track_unsynced(food.level, food.saturation, food.exhaustion);
        } else {
            sync::forget_track();
        }

        // The events the other mods hear, and the food they left the overlays showing.
        hud::post_events(host);

        if hud::held_food().is_some() {
            hud::tick_flash(flash_alpha_setting(&*host));
        } else {
            hud::reset_flash();
        }
    }

    /// A player joined: forget what their client was last told, so the next tick sends it again.
    fn player_logged_in(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        sync::forget_player(event.player);
    }

    /// A player left: forget what their client was told, so the map does not grow forever.
    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        sync::forget_player(event.player);
    }

    /// Each server tick: send each player's client their exhaustion and saturation when they
    /// moved, and the rules the estimate needs when they changed.
    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        let natural_regeneration = match host.game_rule("minecraft:natural_health_regeneration") {
            Ok(GameRuleValue::Bool(on)) => on,
            _ => true,
        };
        for player in host.players().server_players() {
            let Some(food) = player.food(&*host) else {
                continue;
            };
            let peaceful = player
                .level(&*host)
                .and_then(|level| level.difficulty(&*host))
                == Some("peaceful");
            let flags = sync::flags_of(natural_regeneration, peaceful);
            if sync::remember_sent(player.uuid(), food.exhaustion, food.saturation, flags) {
                let bytes = sync::encode(food.exhaustion, food.saturation, flags);
                // A peer without the mod refuses it; nothing to do then.
                let _ = player.send_payload(host, &sync::payload_id(), PayloadBytes(bytes));
            }
        }
    }
}

/// The flash's alpha, as the overlays paint with it.
pub use hud::flash_alpha;
