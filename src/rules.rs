//! The rules of AppleSkin, without the game: what a food gives, what the health estimate is,
//! where the HUD icons sit, and what the estimate says on a server without the mod.
//!
//! Every rule here is a pure function of its arguments, so each one is tested on its own, with
//! no host and no game running.

use mod_api::Tag;

/// A HUD icon's size in GUI pixels, as vanilla's status rows.
pub const ICON: f32 = 9.0;

/// `FoodData.MAX_FOOD`: the food level's maximum.
pub const MAX_FOOD: i32 = 20;

/// `FoodHelper.MAX_EXHAUSTION`: the exhaustion at which a saturation or a food point is taken.
pub const MAX_EXHAUSTION: f32 = 4.0;

/// `FoodHelper.REGEN_EXHAUSTION_INCREMENT`: the exhaustion one regeneration costs.
pub const REGEN_EXHAUSTION_INCREMENT: f32 = 6.0;

/// The food level at which the player regenerates (`FoodData.SATURATION_LEVEL`).
pub const REGEN_FOOD_LEVEL: i32 = 18;

/// One effect a food applies when it is eaten (`Consumable`'s `on_consume_effects`).
#[derive(Clone, Debug, PartialEq)]
pub struct Effect {
    /// The effect's id, as the item names it (`minecraft:poison`).
    pub id: String,
    /// The effect's amplifier: level II is 1.
    pub amplifier: u32,
    /// The effect's duration in ticks.
    pub duration: f64,
}

/// What a food item is, read from its components.
#[derive(Clone, Debug, PartialEq)]
pub struct ParsedFood {
    /// The hunger points it restores (`minecraft:food`'s `nutrition`).
    pub nutrition: i32,
    /// The saturation it adds (`minecraft:food`'s `saturation`).
    pub saturation: f32,
    /// Whether it can be eaten with a full bar (`can_always_eat`).
    pub always: bool,
    /// The effects it applies when eaten.
    pub effects: Vec<Effect>,
}

/// What a food gives the player, once the game has told us how harmful its effects are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Food {
    /// The hunger points it restores.
    pub nutrition: i32,
    /// The saturation it adds.
    pub saturation: f32,
    /// Can be eaten with a full bar (a golden apple).
    pub always: bool,
    /// Has a harmful effect: AppleSkin draws it with the hunger icons (`FoodHelper.isRotten`).
    pub rotten: bool,
    /// Health its Regeneration effect gives (`getEstimatedHealthIncrement`'s second part).
    pub regeneration: f32,
}

/// A number tag as an `f64`, whatever width the item report gave it.
pub fn number(tag: &Tag) -> Option<f64> {
    Some(match tag {
        Tag::Byte(v) => f64::from(*v),
        Tag::Short(v) => f64::from(*v),
        Tag::Int(v) => f64::from(*v),
        Tag::Long(v) => *v as f64,
        Tag::Float(bits) => f64::from(f32::from_bits(*bits)),
        Tag::Double(bits) => f64::from_bits(*bits),
        _ => return None,
    })
}

/// A string tag's text.
pub fn string(tag: &Tag) -> Option<String> {
    match tag {
        Tag::String(s) => s.to_string().ok(),
        _ => None,
    }
}

/// The elements of a list tag.
pub fn elements(tag: &Tag) -> &[Tag] {
    match tag {
        Tag::List(items) => items,
        _ => &[],
    }
}

/// The food values of `food` and its `consumable`, None when the tag holds no food.
///
/// The parse is the item's own (`ItemResource::value`: its override, else the item's default,
/// none where it was removed), so food a data pack or another mod changed reads as the player
/// sees it.
pub fn food_from_tags(food: &Tag, consumable: Option<&Tag>) -> Option<ParsedFood> {
    let nutrition = number(food.get("nutrition")?)? as i32;
    let saturation = food.get("saturation").and_then(number).unwrap_or(0.0) as f32;
    let always = food
        .get("can_always_eat")
        .and_then(number)
        .is_some_and(|v| v != 0.0);

    // What eating it applies: the effects of its `Consumable`.
    let mut effects = Vec::new();
    if let Some(consumable) = consumable {
        if let Some(on_consume) = consumable.get("on_consume_effects") {
            for consume_effect in elements(on_consume) {
                let Some(consumed) = consume_effect.get("effects") else {
                    continue;
                };
                for effect in elements(consumed) {
                    let Some(id) = effect.get("id").and_then(string) else {
                        continue;
                    };
                    effects.push(Effect {
                        id,
                        amplifier: effect.get("amplifier").and_then(number).unwrap_or(0.0) as u32,
                        duration: effect.get("duration").and_then(number).unwrap_or(0.0),
                    });
                }
            }
        }
    }
    Some(ParsedFood {
        nutrition,
        saturation,
        always,
        effects,
    })
}

/// The health the Regeneration effect of `effects` gives.
///
/// One Regeneration tick heals one half heart every `50 >> amplifier` ticks, so the effect gives
/// `duration / interval` hearts.
pub fn regeneration_of(effects: &[Effect]) -> f32 {
    for effect in effects {
        if effect.id.strip_prefix("minecraft:").unwrap_or(&effect.id) == "regeneration" {
            let interval = (50_u32 >> effect.amplifier.min(31)).max(1) as f64;
            return (effect.duration / interval).floor() as f32;
        }
    }
    0.0
}

/// The effects `MobEffectCategory.HARMFUL` holds, by name.
///
/// The game knows an effect's category (`EffectKey::category`); this list is the fallback for
/// an effect the registry does not know, so a modded harmful effect still reads as harmful when
/// the game cannot tell us.
pub fn is_harmful(effect: &str) -> bool {
    matches!(
        effect.strip_prefix("minecraft:").unwrap_or(effect),
        "slowness"
            | "mining_fatigue"
            | "instant_damage"
            | "nausea"
            | "blindness"
            | "hunger"
            | "weakness"
            | "poison"
            | "wither"
            | "levitation"
            | "unluck"
            | "bad_luck"
            | "darkness"
            | "wind_charged"
            | "weaving"
            | "oozing"
            | "infested"
            | "raid_omen"
            | "trial_omen"
    )
}

/// `FoodHelper.canConsume`: `Player.canEat`.
pub fn can_consume(level: i32, food: &Food) -> bool {
    food.always || level < MAX_FOOD
}

/// The health the player would regain from a bar of `food`, `saturation` and `exhaustion`.
///
/// This is `FoodHelper.getEstimatedHealthIncrement`: the game's own regeneration loop, run to
/// its end, with the food's saturation as it starts.
pub fn estimated_health(mut food: i32, mut saturation: f32, mut exhaustion: f32) -> f32 {
    if !exhaustion.is_finite() || !saturation.is_finite() {
        return 0.0;
    }
    let mut health = 0.0_f32;
    // The game's loop ends on its own; a bound keeps odd values from spinning.
    for _ in 0..10_000 {
        if food < REGEN_FOOD_LEVEL {
            break;
        }
        while exhaustion > MAX_EXHAUSTION {
            exhaustion -= MAX_EXHAUSTION;
            if saturation > 0.0 {
                saturation = (saturation - 1.0).max(0.0);
            } else {
                food -= 1;
            }
        }
        if food >= MAX_FOOD && saturation > f32::MIN_POSITIVE {
            let limited = saturation.min(REGEN_EXHAUSTION_INCREMENT);
            let next_up = f32::from_bits(MAX_EXHAUSTION.to_bits() + 1);
            let until_above_max = next_up - exhaustion;
            let iterations = ((until_above_max / limited).ceil() as i32).max(1);
            health += limited / REGEN_EXHAUSTION_INCREMENT * iterations as f32;
            exhaustion += limited * iterations as f32;
        } else if food >= REGEN_FOOD_LEVEL {
            health += 1.0;
            exhaustion += REGEN_EXHAUSTION_INCREMENT;
        }
    }
    health
}

/// Java's `java.util.Random`, which AppleSkin seeds with the HUD's tick as vanilla's HUD does.
pub struct JavaRandom(u64);

impl JavaRandom {
    const MASK: u64 = (1 << 48) - 1;

    /// The seed Java's `Random(long)` scrambles.
    pub fn new(seed: i64) -> Self {
        Self((seed as u64 ^ 0x5DEE_CE66D) & Self::MASK)
    }

    /// The next `bits` of randomness, as `Random.next` returns them.
    fn next(&mut self, bits: u32) -> i32 {
        self.0 = self.0.wrapping_mul(0x5DEE_CE66D).wrapping_add(0xB) & Self::MASK;
        (self.0 >> (48 - bits)) as i32
    }

    /// The next number below `bound`, as `Random.nextInt(bound)` returns it.
    pub fn next_int(&mut self, bound: i32) -> i32 {
        let m = bound - 1;
        let mut u = self.next(31);
        if bound & m == 0 {
            return ((bound as i64 * u as i64) >> 31) as i32;
        }
        loop {
            let r = u % bound;
            if u.wrapping_sub(r).wrapping_add(m) >= 0 {
                return r;
            }
            u = self.next(31);
        }
    }
}

/// Where each heart and each food icon sits against its bar's origin, with the shake.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Offsets {
    /// The hearts' offsets from the health row's left edge.
    pub health: Vec<(i32, i32)>,
    /// The food icons' offsets from the food row's right edge.
    pub food: Vec<(i32, i32)>,
}

/// What the HUD's own state is, as the icons need it: the rows' sizes and the shake.
#[derive(Clone, Copy, Debug, Default)]
pub struct HudState {
    /// The HUD's tick, which seeds the shake.
    pub tick: i32,
    /// The player's health.
    pub health: f32,
    /// The player's maximum health.
    pub max_health: f32,
    /// The player's absorption.
    pub absorption: f32,
}

/// The icons' offsets for a HUD state, with vanilla's shake replayed.
pub fn offsets(hud: &HudState, level: i32, saturation: f32, animate: bool) -> Offsets {
    let absorption = hud.absorption.ceil();
    let bars = ((hud.max_health + absorption) / 2.0).ceil() as i32;
    let bars = if (0..=1000).contains(&bars) { bars } else { 0 };
    let rows = (bars as f32 / 10.0).ceil() as i32;
    let row_height = (10 - (rows - 2)).max(3);

    let (mut shake_health, mut shake_food) = (false, false);
    if animate {
        shake_food = saturation <= 0.0 && hud.tick.rem_euclid(level * 3 + 1) == 0;
        shake_health = hud.health.ceil() <= 4.0;
    }
    let mut random = JavaRandom::new(i64::from(hud.tick.wrapping_mul(312_871)));

    let mut health = vec![(0, 0); bars as usize];
    for i in (0..bars).rev() {
        let row = ((i + 1) as f32 / 10.0).ceil() as i32 - 1;
        let mut y = -(row * row_height);
        if shake_health {
            y += random.next_int(2);
        }
        health[i as usize] = (i % 10 * 8, y);
    }
    let mut food = Vec::with_capacity(10);
    for i in 0..10 {
        let mut y = 0;
        if shake_food {
            y += random.next_int(3) - 1;
        }
        food.push((-(i * 8) - 9, y));
    }
    Offsets { health, food }
}

/// White with the alpha `alpha` (0 to 1), as a tint.
pub fn argb(alpha: f32) -> u32 {
    (((alpha.clamp(0.0, 1.0) * 255.0).round() as u32) << 24) | 0x00FF_FFFF
}

/// `DecimalFormat("#.##")`: up to two decimals, none when whole.
pub fn up_to_two_decimals(value: f32) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// What the client works out by itself on a server without the mod.
///
/// The game sends the food level and the saturation when the level moves or the saturation
/// reaches 0, and each time the server passed a point with nothing to take from the saturation
/// that is what moves them. So the client counts the exhaustion itself, keeps it in a cycle, and
/// moves the saturation down as the cycle wraps.
#[derive(Clone, Copy, Debug, Default)]
pub struct Track {
    /// Whether the track has started.
    pub valid: bool,
    /// The exhaustion count the game last showed.
    pub last_count: f32,
    /// The food level the game last showed.
    pub last_food: i32,
    /// The saturation the game last showed.
    pub last_saturation: f32,
    /// The exhaustion as the client counts it.
    pub exhaustion: f32,
    /// The saturation as the client follows it down.
    pub saturation: f32,
}

/// One client tick of the estimate, with the game's own food values of the local player.
pub fn advance_track(t: &mut Track, level: i32, saturation: f32, count: f32) {
    if !t.valid {
        *t = Track {
            valid: true,
            last_count: count,
            last_food: level,
            last_saturation: saturation,
            exhaustion: 0.0,
            saturation,
        };
        return;
    }

    // What the client counted since the last tick; a smaller count is a fresh one (a respawn).
    let delta = count - t.last_count;
    t.last_count = count;
    if delta > 0.0 {
        t.exhaustion += delta;
    }

    // The game sends the food level and the saturation when the level moves or the saturation
    // reaches 0, and each time the server passed a point with nothing to take from the saturation
    // that is what moves them: so at that tick the exhaustion is just past 0.
    let food_dropped = level < t.last_food;
    let saturation_ran_out = saturation <= 0.0 && t.last_saturation > 0.0 && level == t.last_food;
    if food_dropped || saturation_ran_out {
        t.exhaustion = 0.0;
    } else {
        while t.exhaustion >= MAX_EXHAUSTION {
            t.exhaustion -= MAX_EXHAUSTION;
            t.saturation = (t.saturation - 1.0).max(0.0);
        }
    }

    // A saturation the game sent is exact.
    if saturation != t.last_saturation || level != t.last_food {
        t.saturation = saturation;
    }
    t.last_food = level;
    t.last_saturation = saturation;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    fn hud(health: f32, max_health: f32, absorption: f32, tick: i32) -> HudState {
        HudState {
            tick,
            health,
            max_health,
            absorption,
        }
    }

    fn food(nutrition: i32, always: bool) -> Food {
        Food {
            nutrition,
            saturation: 0.0,
            always,
            rotten: false,
            regeneration: 0.0,
        }
    }

    // ---- Java's Random, which the HUD shake replays -----------------------------------------

    #[test]
    fn java_random_seed_zero_matches_java() {
        let mut random = JavaRandom::new(0);
        let got: Vec<i32> = (0..5).map(|_| random.next_int(100)).collect();
        assert_eq!(got, [60, 48, 29, 47, 15]);
    }

    #[test]
    fn java_random_seed_42_matches_java() {
        let mut random = JavaRandom::new(42);
        let got: Vec<i32> = (0..5).map(|_| random.next_int(100)).collect();
        assert_eq!(got, [30, 63, 48, 84, 70]);
    }

    #[test]
    fn java_random_is_deterministic() {
        let mut a = JavaRandom::new(7);
        let mut b = JavaRandom::new(7);
        for _ in 0..32 {
            assert_eq!(a.next_int(17), b.next_int(17));
        }
    }

    #[test]
    fn java_random_next_int_stays_in_range() {
        let mut random = JavaRandom::new(12345);
        for bound in [2, 3, 4, 7, 10, 64, 100, 1000] {
            for _ in 0..200 {
                let value = random.next_int(bound);
                assert!((0..bound).contains(&value), "{value} outside 0..{bound}");
            }
        }
    }

    // ---- The health estimate ---------------------------------------------------------------

    #[test]
    fn estimated_health_needs_a_hungry_player() {
        assert_eq!(estimated_health(17, 20.0, 0.0), 0.0);
        assert_eq!(estimated_health(0, 20.0, 0.0), 0.0);
    }

    #[test]
    fn estimated_health_without_saturation_is_small() {
        let health = estimated_health(20, 0.0, 0.0);
        assert!(health > 0.0, "a full bar still regenerates");
        assert!(health <= 4.0, "without saturation it cannot be much");
    }

    #[test]
    fn estimated_health_saturation_helps() {
        let dry = estimated_health(20, 0.0, 0.0);
        let wet = estimated_health(20, 20.0, 0.0);
        assert!(wet > dry, "{wet} should beat {dry}");
        assert!(wet.is_finite());
    }

    #[test]
    fn estimated_health_rejects_non_finite_inputs() {
        assert_eq!(estimated_health(20, f32::NAN, 0.0), 0.0);
        assert_eq!(estimated_health(20, 20.0, f32::INFINITY), 0.0);
    }

    #[test]
    fn estimated_health_survives_extreme_exhaustion() {
        let health = estimated_health(20, 20.0, 1_000_000.0);
        assert!(health.is_finite());
        assert!(health >= 0.0);
    }

    // ---- Food rules -------------------------------------------------------------------------

    #[test]
    fn can_consume_below_a_full_bar() {
        assert!(can_consume(19, &food(4, false)));
        assert!(can_consume(0, &food(4, false)));
    }

    #[test]
    fn can_consume_stops_at_a_full_bar() {
        assert!(!can_consume(20, &food(4, false)));
    }

    #[test]
    fn can_consume_honours_always_eat() {
        assert!(can_consume(20, &food(4, true)));
    }

    #[test]
    fn harmful_effects_are_recognised() {
        for effect in ["poison", "minecraft:poison", "wither", "minecraft:darkness"] {
            assert!(is_harmful(effect), "{effect}");
        }
    }

    #[test]
    fn beneficial_effects_are_not_harmful() {
        for effect in ["regeneration", "minecraft:speed", "minecraft:absorption"] {
            assert!(!is_harmful(effect), "{effect}");
        }
    }

    #[test]
    fn regeneration_counts_its_ticks() {
        let effects = [Effect {
            id: "minecraft:regeneration".to_string(),
            amplifier: 1,
            duration: 200.0,
        }];
        // Amplifier I heals every 25 ticks: 200 ticks is 8 hearts.
        assert_eq!(regeneration_of(&effects), 8.0);
    }

    #[test]
    fn a_food_without_effects_regenerates_nothing() {
        assert_eq!(regeneration_of(&[]), 0.0);
    }

    // ---- Display helpers --------------------------------------------------------------------

    #[test]
    fn whole_numbers_lose_the_decimals() {
        assert_eq!(up_to_two_decimals(1.0), "1");
        assert_eq!(up_to_two_decimals(0.0), "0");
    }

    #[test]
    fn trailing_zeroes_are_trimmed() {
        assert_eq!(up_to_two_decimals(1.2), "1.2");
        assert_eq!(up_to_two_decimals(2.50), "2.5");
    }

    #[test]
    fn two_decimals_are_kept() {
        assert_eq!(up_to_two_decimals(1.25), "1.25");
        assert_eq!(up_to_two_decimals(0.05), "0.05");
    }

    #[test]
    fn argb_zero_is_transparent_white() {
        assert_eq!(argb(0.0), 0x00FF_FFFF);
    }

    #[test]
    fn argb_one_is_opaque_white() {
        assert_eq!(argb(1.0), 0xFFFF_FFFF);
    }

    #[test]
    fn argb_clamps_outside_the_unit_range() {
        assert_eq!(argb(-2.0), argb(0.0));
        assert_eq!(argb(2.0), argb(1.0));
    }

    // ---- Icon offsets -----------------------------------------------------------------------

    #[test]
    fn food_icons_run_right_to_left() {
        let out = offsets(&hud(20.0, 20.0, 0.0, 0), 20, 20.0, false);
        assert_eq!(out.food.len(), 10);
        assert_eq!(out.food[0], (-9, 0));
        assert_eq!(out.food[9], (-81, 0));
    }

    #[test]
    fn ten_health_icons_sit_in_one_row() {
        let out = offsets(&hud(20.0, 20.0, 0.0, 0), 20, 20.0, false);
        assert_eq!(out.health.len(), 10);
        assert_eq!(out.health[0], (0, 0));
        assert_eq!(out.health[9], (72, 0));
    }

    #[test]
    fn absorption_adds_another_health_bar() {
        let out = offsets(&hud(20.0, 20.0, 2.0, 0), 20, 20.0, false);
        assert_eq!(out.health.len(), 11);
    }

    #[test]
    fn shake_stays_within_one_pixel() {
        let out = offsets(&hud(4.0, 20.0, 0.0, 0), 20, 0.0, true);
        for (_, y) in out.health {
            assert!((-1..=1).contains(&y), "health y {y}");
        }
        for (_, y) in out.food {
            assert!((-1..=1).contains(&y), "food y {y}");
        }
    }

    // ---- The unsynced estimate --------------------------------------------------------------

    #[test]
    fn track_starts_from_the_games_values() {
        let mut track = Track::default();
        advance_track(&mut track, 18, 3.5, 1.0);
        assert!(track.valid);
        assert_eq!(track.last_food, 18);
        assert!(close(track.saturation, 3.5));
        assert_eq!(track.exhaustion, 0.0);
    }

    #[test]
    fn track_accumulates_the_delta() {
        let mut track = Track::default();
        advance_track(&mut track, 18, 3.5, 1.0);
        advance_track(&mut track, 18, 3.5, 2.25);
        assert!(close(track.exhaustion, 1.25));
    }

    #[test]
    fn track_resets_when_food_drops() {
        let mut track = Track {
            valid: true,
            last_count: 0.0,
            last_food: 20,
            last_saturation: 5.0,
            exhaustion: 3.0,
            saturation: 5.0,
        };
        advance_track(&mut track, 19, 5.0, 0.0);
        assert_eq!(track.exhaustion, 0.0);
    }

    #[test]
    fn track_resets_when_saturation_runs_out() {
        let mut track = Track {
            valid: true,
            last_count: 0.0,
            last_food: 20,
            last_saturation: 2.0,
            exhaustion: 3.0,
            saturation: 2.0,
        };
        advance_track(&mut track, 20, 0.0, 0.0);
        assert_eq!(track.exhaustion, 0.0);
        assert_eq!(track.saturation, 0.0);
    }

    #[test]
    fn track_wraps_exhaustion_into_saturation() {
        let mut track = Track {
            valid: true,
            last_count: 0.0,
            last_food: 20,
            last_saturation: 5.0,
            exhaustion: 3.9,
            saturation: 5.0,
        };
        advance_track(&mut track, 20, 5.0, 0.2);
        assert!(close(track.exhaustion, 0.1), "{:?}", track.exhaustion);
        assert!(close(track.saturation, 4.0), "{:?}", track.saturation);
    }

    // ---- Reading a food from its components ------------------------------------------------

    fn tag_food(nutrition: i32, saturation: f32, always: bool) -> Tag {
        Tag::compound([
            ("nutrition", Tag::Int(nutrition)),
            ("saturation", Tag::Float(saturation.to_bits())),
            ("can_always_eat", Tag::Byte(if always { 1 } else { 0 })),
        ])
    }

    fn effect(id: &str, duration: i32, amplifier: i32) -> Tag {
        Tag::compound([
            ("id", Tag::String(id.into())),
            ("duration", Tag::Int(duration)),
            ("amplifier", Tag::Byte(amplifier as i8)),
        ])
    }

    fn consumable(effects: Vec<Tag>) -> Tag {
        Tag::compound([(
            "on_consume_effects",
            Tag::List(vec![Tag::compound([("effects", Tag::List(effects))])]),
        )])
    }

    /// Whether the food would be drawn rotten, as the host decides it from the effect names.
    fn rotten_of(food: &ParsedFood) -> bool {
        food.effects.iter().any(|effect| is_harmful(&effect.id))
    }

    #[test]
    fn food_reads_its_numbers() {
        let food = food_from_tags(&tag_food(6, 7.2, false), None).expect("food");
        assert_eq!(food.nutrition, 6);
        assert!(close(food.saturation, 7.2));
        assert!(!food.always);
        assert!(food.effects.is_empty());
    }

    #[test]
    fn food_reads_can_always_eat() {
        let food = food_from_tags(&tag_food(4, 1.2, true), None).expect("food");
        assert!(food.always);
    }

    #[test]
    fn food_needs_a_nutrition_value() {
        let tag = Tag::compound([("saturation", Tag::Float(1.0f32.to_bits()))]);
        assert!(food_from_tags(&tag, None).is_none());
    }

    #[test]
    fn food_marks_harmful_effects_rotten() {
        let tag = consumable(vec![effect("minecraft:poison", 100, 0)]);
        let food = food_from_tags(&tag_food(4, 0.4, false), Some(&tag)).expect("food");
        assert!(rotten_of(&food));
    }

    #[test]
    fn food_keeps_beneficial_effects_clean() {
        let tag = consumable(vec![effect("minecraft:speed", 100, 0)]);
        let food = food_from_tags(&tag_food(4, 0.4, false), Some(&tag)).expect("food");
        assert!(!rotten_of(&food));
        assert_eq!(regeneration_of(&food.effects), 0.0);
    }

    #[test]
    fn food_counts_regeneration_ticks() {
        let tag = consumable(vec![effect("minecraft:regeneration", 100, 0)]);
        let food = food_from_tags(&tag_food(4, 0.4, false), Some(&tag)).expect("food");
        assert_eq!(regeneration_of(&food.effects), 2.0);

        let stronger = consumable(vec![effect("minecraft:regeneration", 100, 1)]);
        let food = food_from_tags(&tag_food(4, 0.4, false), Some(&stronger)).expect("food");
        assert_eq!(regeneration_of(&food.effects), 4.0);
    }
}
