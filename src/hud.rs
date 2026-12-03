//! The HUD overlays: the saturation over the hunger icons, the exhaustion under them, the hunger
//! the held food would restore, and the hearts it would heal.
//!
//! Each overlay is a HUD layer of its own, anchored to the vanilla row it belongs to, so the
//! rows stay where the game puts them. The rows' heights are read from the game as the layers
//! beneath them run, which keeps the overlays on the right row when another mod moves it.

use std::sync::Mutex;

use mod_api::{
    ClientHost, ComponentId, DrawContext, EffectCategory, GameMode, GuiLayerPlacement, Hand,
    HudMode, ItemResource, ItemStack, RegisterGuiLayersEvent, Tag,
};

use crate::events::{Hidden, HudOverlayEvent, Overlay};
use crate::rules::{
    Food, HudState, ICON, MAX_EXHAUSTION, MAX_FOOD, Offsets, argb, can_consume, estimated_health,
    food_from_tags, offsets, regeneration_of,
};
use crate::sync;

/// The HUD layer that holds the health row.
const PLAYER_HEALTH_LAYER: &str = "minecraft:player_health";
/// The HUD layer that holds the food row.
const FOOD_LAYER: &str = "minecraft:food_level";

/// The layer that notes the health row's height.
const HEALTH_HEIGHT_LAYER: &str = "appleskin:health_height";
/// The layer that notes the food row's height and draws the exhaustion strip.
const FOOD_HEIGHT_LAYER: &str = "appleskin:food_height";
/// The layer that draws the hearts the held food would heal.
const HEALTH_OVERLAY_LAYER: &str = "appleskin:health_restored";
/// The layer that draws the saturation and the hunger the held food would restore.
const FOOD_OVERLAY_LAYER: &str = "appleskin:food_overlay";

/// Vanilla's first status row sits this far above the screen's bottom edge.
const DEFAULT_ROW_HEIGHT: i32 = 39;

/// Vanilla's HUD sprites, named by path alone.
const FOOD_FULL: &str = "gui/sprites/hud/food_full";
const FOOD_HALF: &str = "gui/sprites/hud/food_half";
const FOOD_EMPTY: &str = "gui/sprites/hud/food_empty";
const FOOD_FULL_HUNGER: &str = "gui/sprites/hud/food_full_hunger";
const FOOD_HALF_HUNGER: &str = "gui/sprites/hud/food_half_hunger";
const FOOD_EMPTY_HUNGER: &str = "gui/sprites/hud/food_empty_hunger";
const HEART_CONTAINER: &str = "gui/sprites/hud/heart/container";
const HEART_FULL: &str = "gui/sprites/hud/heart/full";
const HEART_HALF: &str = "gui/sprites/hud/heart/half";
const HEART_HARDCORE_CONTAINER: &str = "gui/sprites/hud/heart/container_hardcore";
const HEART_HARDCORE_FULL: &str = "gui/sprites/hud/heart/full_hardcore";
const HEART_HARDCORE_HALF: &str = "gui/sprites/hud/heart/half_hardcore";

/// AppleSkin's sheet as a GUI sprite of the mod (`textures/icons.png`, 256x256).
const SHEET: &str = "appleskin:gui/atlases/icons/appleskin/gui/icons";

/// The rows' heights above the screen's bottom edge, as the layers beneath them note them.
#[derive(Clone, Copy, Debug)]
struct Rows {
    /// The left column's height: where the health row draws.
    left: i32,
    /// The right column's height: where the food row draws.
    right: i32,
}

static ROWS: Mutex<Rows> = Mutex::new(Rows {
    left: DEFAULT_ROW_HEIGHT,
    right: DEFAULT_ROW_HEIGHT,
});

/// The food the player could eat now, read once a tick.
#[derive(Clone, Copy, Debug)]
pub struct Held {
    /// What the food gives.
    pub food: Food,
    /// Whether the food is in the off hand.
    pub offhand: bool,
}

static HELD: Mutex<Option<Held>> = Mutex::new(None);

/// The food the player could eat now, as the last tick found it.
pub fn held_food() -> Option<Held> {
    HELD.lock().ok().and_then(|h| *h)
}

/// Remember the food the player could eat now.
pub fn set_held_food(held: Option<Held>) {
    if let Ok(mut slot) = HELD.lock() {
        *slot = held;
    }
}

/// AppleSkin's flash: a wave stepped each client tick, 0 to 1, scaled by the setting.
struct Flash {
    unclamped: f32,
    direction: f32,
    alpha: f32,
}

static FLASH: Mutex<Flash> = Mutex::new(Flash {
    unclamped: 0.0,
    direction: 1.0,
    alpha: 0.0,
});

/// Step the flash's wave, scaled by `max_alpha`.
pub fn tick_flash(max_alpha: f32) {
    if let Ok(mut f) = FLASH.lock() {
        f.unclamped += f.direction * 0.125;
        if f.unclamped >= 1.5 {
            f.direction = -1.0;
        } else if f.unclamped <= -0.5 {
            f.direction = 1.0;
        }
        f.alpha = f.unclamped.clamp(0.0, 1.0) * max_alpha.clamp(0.0, 1.0);
    }
}

/// Start the flash's wave again.
pub fn reset_flash() {
    if let Ok(mut f) = FLASH.lock() {
        f.unclamped = 0.0;
        f.alpha = 0.0;
        f.direction = 1.0;
    }
}

/// The flash's alpha, as the overlays paint with it.
pub fn flash_alpha() -> f32 {
    FLASH.lock().map(|f| f.alpha).unwrap_or(0.0)
}

/// Which overlays a listener hid on the last tick.
static HIDDEN: Mutex<Option<Hidden>> = Mutex::new(None);

/// Whether `overlay` was hidden by a listener on the last tick.
pub fn hidden(overlay: Overlay) -> bool {
    HIDDEN
        .lock()
        .ok()
        .and_then(|h| *h)
        .is_some_and(|h| h.is(overlay))
}

/// Record which overlays the listeners hid on the last tick.
pub fn set_hidden(hidden: Hidden) {
    if let Ok(mut slot) = HIDDEN.lock() {
        *slot = Some(hidden);
    }
}

/// What the HUD needs of the local player, read once a frame.
pub struct Snapshot {
    /// The HUD's tick, which seeds the shake.
    pub tick: i32,
    /// The player's health.
    pub health: f32,
    /// The player's maximum health.
    pub max_health: f32,
    /// The player's absorption.
    pub absorption: f32,
    /// The player's food level.
    pub food_level: i32,
    /// The player's saturation, as the bar shows it.
    pub saturation: f32,
    /// The player's exhaustion, as the bar shows it.
    pub exhaustion: f32,
    /// Whether the world is hardcore.
    pub hardcore: bool,
    /// Whether the player is poisoned or withered.
    pub harmed: bool,
    /// Whether the player has Regeneration.
    pub regenerating: bool,
    /// Whether the world is peaceful.
    pub peaceful: bool,
    /// Whether natural health regeneration is on.
    pub natural_regeneration: bool,
    /// Whether the player rides a mount that shows its own hearts, so the food row is not drawn.
    pub on_mount: bool,
}

impl Snapshot {
    /// The state the icons' offsets need.
    fn hud_state(&self) -> HudState {
        HudState {
            tick: self.tick,
            health: self.health,
            max_health: self.max_health,
            absorption: self.absorption,
        }
    }
}

/// The local player's food state, None when the HUD does not apply to them.
pub fn snapshot(host: &dyn ClientHost) -> Option<Snapshot> {
    if host.hud_mode() != HudMode::AllVisible {
        return None;
    }
    let player = host.local_player()?;
    if !matches!(
        player.game_mode(host),
        Some(GameMode::Survival | GameMode::Adventure)
    ) {
        return None;
    }
    let living = host.living(player.entity())?;
    let food = player.food(host)?;
    let affected = |id: &str| {
        host.effect_key(id)
            .is_some_and(|key| living.potion_affected(host, key))
    };
    let synced = sync::sync_state();
    Some(Snapshot {
        tick: host.gui_ticks(),
        health: living.health(host).unwrap_or(MAX_FOOD as f32),
        max_health: living.max_health(host).unwrap_or(MAX_FOOD as f32),
        absorption: living.absorption(host).unwrap_or(0.0),
        food_level: food.level,
        saturation: sync::saturation_shown(food.saturation),
        exhaustion: sync::exhaustion_shown(food.exhaustion),
        hardcore: player
            .level(host)
            .and_then(|level| level.is_hardcore(host))
            .unwrap_or(false),
        harmed: affected("minecraft:poison") || affected("minecraft:wither"),
        regenerating: affected("minecraft:regeneration"),
        peaceful: synced.is_some_and(|s| s.peaceful),
        natural_regeneration: synced.map_or(true, |s| s.natural_regeneration),
        on_mount: on_mount(host, &player),
    })
}

/// Whether the player rides a mount that shows hearts of its own, so the food row is not drawn.
fn on_mount(host: &dyn ClientHost, player: &mod_api::PlayerRef) -> bool {
    let Some(vehicle) = player.entity().vehicle(host) else {
        return false;
    };
    vehicle.shows_vehicle_health(host) == Some(true)
        && host
            .living(vehicle)
            .and_then(|living| living.max_health(host))
            .is_some_and(|max| (max + 0.5) as i32 / 2 != 0)
}

/// The food values of `stack`, None when it is not food.
///
/// The components are the stack's own (`ItemResource::value`: its override, else the item's
/// default, none where it was removed), so food a data pack or another mod changed reads as the
/// player sees it.
pub fn food_of(host: &dyn ClientHost, stack: &ItemStack) -> Option<Food> {
    let resource = ItemResource::of(stack);
    let component = |id: &str| -> Option<Tag> {
        ComponentId::new(id).and_then(|id| resource.value(host, &id))
    };
    let parsed = food_from_tags(
        &component("minecraft:food")?,
        component("minecraft:consumable").as_ref(),
    )?;
    Some(Food {
        nutrition: parsed.nutrition,
        saturation: parsed.saturation,
        always: parsed.always,
        rotten: parsed
            .effects
            .iter()
            .any(|effect| is_harmful_effect(host, &effect.id)),
        regeneration: regeneration_of(&parsed.effects),
    })
}

/// Whether an effect is harmful: the game knows an effect's category, and the name is the
/// fallback for an effect the registry does not know.
pub fn is_harmful_effect(host: &dyn ClientHost, id: &str) -> bool {
    match host.effect_key(id).and_then(|key| key.category(host)) {
        Some(EffectCategory::Harmful) => true,
        Some(_) => false,
        None => crate::rules::is_harmful(id),
    }
}

/// The food in `hand`, None for an empty hand or one that holds no food.
pub fn hand_food(host: &dyn ClientHost, hand: Hand) -> Option<Food> {
    let player = host.local_player()?;
    let living = host.living(player.entity())?;
    let stack = living.with_hand_item(host, hand, |view| view.project())??;
    food_of(host, &stack)}

/// The food the player could eat now: the main hand's, or the off hand's when that is allowed.
pub fn query_held(host: &dyn ClientHost, level: i32, offhand: bool) -> Option<Held> {
    let player = host.local_player()?;
    let can_eat = |food: &Food| {
        player
            .can_eat(host, food.always)
            .unwrap_or_else(|| can_consume(level, food))
    };
    if let Some(food) = hand_food(host, Hand::Main)
        && can_eat(&food)
    {
        return Some(Held {
            food,
            offhand: false,
        });
    }
    if !offhand {
        return None;
    }
    hand_food(host, Hand::Off)
        .filter(|food| can_eat(food))
        .map(|food| Held {
            food,
            offhand: true,
        })
}

/// The rows' heights, as the layers beneath them noted them.
fn rows() -> Rows {
    ROWS.lock().map(|r| *r).unwrap_or(Rows {
        left: DEFAULT_ROW_HEIGHT,
        right: DEFAULT_ROW_HEIGHT,
    })
}

/// Note a row's height, as the layer beneath it runs.
fn note_row(host: &dyn ClientHost, left: bool) {
    let Some([current_left, current_right]) = host.gui_status_heights() else {
        return;
    };
    if let Ok(mut rows) = ROWS.lock() {
        if left {
            rows.left = current_left;
        } else {
            rows.right = current_right;
        }
    }
}

/// The health row's top edge, in GUI pixels from the screen's top.
fn health_top(draw: &mut dyn DrawContext) -> f32 {
    let [_, height] = draw.size();
    height - rows().left as f32
}

/// The food row's top edge, in GUI pixels from the screen's top.
fn food_top(draw: &mut dyn DrawContext) -> f32 {
    let [_, height] = draw.size();
    height - rows().right as f32
}

/// The health row's left edge, in GUI pixels from the screen's left.
fn health_left(draw: &mut dyn DrawContext) -> f32 {
    let [width, _] = draw.size();
    (width / 2.0).floor() - 91.0
}

/// The food row's right edge, in GUI pixels from the screen's left.
fn food_right(draw: &mut dyn DrawContext) -> f32 {
    let [width, _] = draw.size();
    (width / 2.0).floor() + 91.0
}

/// A 9x9 vanilla sprite at `(x, y)`.
fn vanilla_icon(draw: &mut dyn DrawContext, sprite: &str, x: f32, y: f32, alpha: f32) {
    let _ = draw.sprite(sprite, [0.0, 0.0, ICON, ICON], [x, y, ICON, ICON], Some(argb(alpha)));
}

/// `drawExhaustionOverlay`: the strip behind the food bar, from the right.
fn draw_exhaustion(draw: &mut dyn DrawContext, exhaustion: f32, right: f32, top: f32) {
    let ratio = (exhaustion / MAX_EXHAUSTION).clamp(0.0, 1.0);
    let width = (ratio * 81.0) as i32 as f32;
    if width <= 0.0 {
        return;
    }
    let _ = draw.sprite(
        SHEET,
        [81.0 - width, 18.0, width, ICON],
        [right - width, top, width, ICON],
        Some(argb(0.75)),
    );
}

/// `drawSaturationOverlay`: AppleSkin's golden outlines, over the icons the saturation covers.
fn draw_saturation(
    draw: &mut dyn DrawContext,
    offsets: &Offsets,
    level: f32,
    gained: f32,
    alpha: f32,
    right: f32,
    top: f32,
) {
    if level + gained < 0.0 {
        return;
    }
    let modified = (level + gained).clamp(0.0, 20.0);
    let end = (modified / 2.0).ceil() as i32;
    let start = if gained != 0.0 {
        (level / 2.0).max(0.0) as i32
    } else {
        0
    };
    for i in start..end {
        let (ox, oy) = offsets.food.get(i as usize).copied().unwrap_or((0, 0));
        let effective = modified / 2.0 - i as f32;
        let u = if effective >= 1.0 {
            27.0
        } else if effective > 0.5 {
            18.0
        } else if effective > 0.25 {
            9.0
        } else {
            0.0
        };
        let _ = draw.sprite(
            SHEET,
            [u, 0.0, ICON, ICON],
            [right + ox as f32, top + oy as f32, ICON, ICON],
            Some(argb(alpha)),
        );
    }
}

/// `drawHungerOverlay`: the icons the food would fill, their empty slot faint behind.
fn draw_hunger(
    draw: &mut dyn DrawContext,
    offsets: &Offsets,
    restored: i32,
    level: i32,
    alpha: f32,
    rotten: bool,
    right: f32,
    top: f32,
) {
    if restored <= 0 {
        return;
    }
    let modified = (level + restored).clamp(0, MAX_FOOD);
    let start = (level / 2).max(0);
    let end = (modified as f32 / 2.0).ceil() as i32;
    let (empty, half, full) = if rotten {
        (FOOD_EMPTY_HUNGER, FOOD_HALF_HUNGER, FOOD_FULL_HUNGER)
    } else {
        (FOOD_EMPTY, FOOD_HALF, FOOD_FULL)
    };
    for i in start..end {
        let (ox, oy) = offsets.food.get(i as usize).copied().unwrap_or((0, 0));
        let (x, y) = (right + ox as f32, top + oy as f32);
        vanilla_icon(draw, empty, x, y, alpha * 0.25);
        let is_half = i * 2 + 1 == modified;
        vanilla_icon(draw, if is_half { half } else { full }, x, y, alpha);
    }
}

/// `drawHealthOverlay`: the hearts the food would heal, their container faint behind.
fn draw_health(
    draw: &mut dyn DrawContext,
    offsets: &Offsets,
    health: f32,
    modified: f32,
    alpha: f32,
    hardcore: bool,
    left: f32,
    top: f32,
) {
    if modified <= health {
        return;
    }
    let fixed = modified.ceil() as i32;
    let start = (health.ceil() as f64 / 2.0).max(0.0) as i32;
    let end = (modified / 2.0).ceil().max(0.0) as i32;
    let (container, half, full) = if hardcore {
        (
            HEART_HARDCORE_CONTAINER,
            HEART_HARDCORE_HALF,
            HEART_HARDCORE_FULL,
        )
    } else {
        (HEART_CONTAINER, HEART_HALF, HEART_FULL)
    };
    for i in start..end {
        let (ox, oy) = offsets.health.get(i as usize).copied().unwrap_or((0, 0));
        let (x, y) = (left + ox as f32, top + oy as f32);
        vanilla_icon(draw, container, x, y, alpha * 0.25);
        let is_half = i * 2 + 1 == fixed;
        vanilla_icon(draw, if is_half { half } else { full }, x, y, alpha);
    }
}

/// The layer beneath the health row: it notes where the row draws.
fn note_health_row(host: &dyn ClientHost, _: &mut dyn DrawContext) {
    note_row(host, true);
}

/// The layer beneath the food row: it notes where the row draws and draws the exhaustion strip.
fn note_food_row(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    note_row(host, false);
    if hidden(Overlay::Exhaustion) {
        return;
    }
    let Some(snapshot) = snapshot(host) else {
        return;
    };
    if snapshot.on_mount {
        return;
    }
    let right = food_right(draw);
    let top = food_top(draw);
    draw_exhaustion(draw, snapshot.exhaustion, right, top);
}

/// The layer over the food row: the saturation, and the hunger the held food would restore.
fn draw_food_overlay(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let show_saturation = crate::setting_on(host, crate::SHOW_SATURATION_HUD_OVERLAY);
    let show_values = crate::setting_on(host, crate::SHOW_FOOD_VALUES_HUD_OVERLAY);
    if !(show_saturation || show_values) {
        return;
    }
    let Some(snapshot) = snapshot(host) else {
        return;
    };
    if snapshot.on_mount {
        return;
    }
    let offsets = offsets(
        &snapshot.hud_state(),
        snapshot.food_level,
        snapshot.saturation,
        crate::setting_on(host, crate::SHOW_VANILLA_ANIMATIONS_OVERLAY),
    );
    let held = held_food();
    let flash = flash_alpha();
    let right = food_right(draw);
    let top = food_top(draw);

    if show_saturation && !hidden(Overlay::Saturation) {
        draw_saturation(draw, &offsets, snapshot.saturation, 0.0, 1.0, right, top);
    }
    if show_values && !hidden(Overlay::HungerRestored) {
        if let Some(held) = held {
            draw_hunger(
                draw,
                &offsets,
                held.food.nutrition,
                snapshot.food_level,
                flash,
                held.food.rotten,
                right,
                top,
            );
            if show_saturation && !hidden(Overlay::Saturation) {
                let new_food = snapshot.food_level + held.food.nutrition;
                let new_saturation = snapshot.saturation + held.food.saturation;
                let gained = if new_saturation > new_food as f32 {
                    new_food as f32 - snapshot.saturation
                } else {
                    held.food.saturation
                };
                draw_saturation(
                    draw,
                    &offsets,
                    snapshot.saturation,
                    gained,
                    flash,
                    right,
                    top,
                );
            }
        }
    }
}

/// The layer over the health row: the hearts the held food would heal.
fn draw_health_overlay(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    if !crate::setting_on(host, crate::SHOW_FOOD_HEALTH_HUD_OVERLAY) {
        return;
    }
    if hidden(Overlay::HealthRestored) {
        return;
    }
    let Some(snapshot) = snapshot(host) else {
        return;
    };
    let Some(held) = held_food() else {
        return;
    };
    // `shouldShowEstimatedHealth`: the estimate is for a hungry player, on a world that heals.
    if snapshot.peaceful
        || snapshot.food_level >= crate::rules::REGEN_FOOD_LEVEL
        || snapshot.harmed
        || snapshot.regenerating
    {
        return;
    }
    let offsets = offsets(
        &snapshot.hud_state(),
        snapshot.food_level,
        snapshot.saturation,
        crate::setting_on(host, crate::SHOW_VANILLA_ANIMATIONS_OVERLAY),
    );
    if offsets.health.is_empty() {
        return;
    }
    let mut increment = 0.0;
    if snapshot.health < snapshot.max_health {
        let level = (snapshot.food_level + held.food.nutrition).min(MAX_FOOD);
        if level >= crate::rules::REGEN_FOOD_LEVEL && snapshot.natural_regeneration {
            let new_saturation = (snapshot.saturation + held.food.saturation).min(level as f32);
            increment = estimated_health(level, new_saturation, snapshot.exhaustion);
        }
        increment += held.food.regeneration;
    }
    let modified = (snapshot.health + increment).min(snapshot.max_health);
    if snapshot.health >= modified {
        return;
    }
    let left = health_left(draw);
    let top = health_top(draw);
    draw_health(
        draw,
        &offsets,
        snapshot.health,
        modified,
        flash_alpha(),
        snapshot.hardcore,
        left,
        top,
    );
}

/// Register the mod's HUD layers.
pub fn register_layers(event: &mut RegisterGuiLayersEvent<'_>) {
    let layers = &mut event.layers;
    layers.register(
        HEALTH_HEIGHT_LAYER.into(),
        GuiLayerPlacement::Below(PLAYER_HEALTH_LAYER.into()),
        Box::new(note_health_row),
    );
    layers.register(
        FOOD_HEIGHT_LAYER.into(),
        GuiLayerPlacement::Below(FOOD_LAYER.into()),
        Box::new(note_food_row),
    );
    layers.register(
        HEALTH_OVERLAY_LAYER.into(),
        GuiLayerPlacement::Above(PLAYER_HEALTH_LAYER.into()),
        Box::new(draw_health_overlay),
    );
    layers.register(
        FOOD_OVERLAY_LAYER.into(),
        GuiLayerPlacement::Above(FOOD_LAYER.into()),
        Box::new(draw_food_overlay),
    );
}

/// The events the mod posts for the other mods, and what the listeners left.
pub fn post_events(host: &mut dyn ClientHost) {
    let mut hidden = Hidden::default();
    let mut held = None;
    if let Some(player) = host.local_player()
        && let Some(food) = player.food(&*host)
    {
        for overlay in Overlay::ALL {
            let mut event = HudOverlayEvent::new(overlay, food.saturation, food.exhaustion);
            host.post(&mut event);
            hidden.set(overlay, event.cancelled);
        }
        let offhand = crate::setting_on(&*host, crate::SHOW_FOOD_VALUES_HUD_OVERLAY_WHEN_OFFHAND);
        if let Some(found) = query_held(&*host, food.level, offhand) {
            let mut event = crate::events::FoodValuesEvent::new(
                found.offhand,
                found.food.nutrition,
                found.food.saturation,
            );
            host.post(&mut event);
            held = Some(Held {
                food: Food {
                    nutrition: event.modified_nutrition,
                    saturation: event.modified_saturation,
                    ..found.food
                },
                offhand: found.offhand,
            });
        }
    }
    set_hidden(hidden);
    set_held_food(held);
}
