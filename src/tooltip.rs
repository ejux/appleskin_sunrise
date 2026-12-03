//! The food values in a food's tooltip: a row of hunger icons and a row of saturation icons.
//!
//! The rows are a tooltip component of their own, so the tooltip lays them out with the rest of
//! its content instead of the mod appending text lines to it.

use mod_api::{
    ClientHost, ClientTooltipComponent, ComponentId, DrawContext, ItemResource, ItemStack,
    RegisterClientTooltipComponentFactoriesEvent, RenderTooltipGatherComponentsEvent,
    TooltipComponent, TooltipComponentData, TooltipElement, TooltipFont,
};

/// The height of one row of icons, in GUI pixels.
const ROW_HEIGHT: i32 = 10;
/// The width of a row of hunger icons, in GUI pixels.
const HUNGER_WIDTH: i32 = 90;
/// The width of a row of saturation icons, in GUI pixels.
const SATURATION_WIDTH: i32 = 80;

/// Vanilla's GUI atlas sprites for the hunger icons.
const TIP_FOOD_FULL: &str = "hud/food_full";
const TIP_FOOD_HALF: &str = "hud/food_half";
const TIP_FOOD_FULL_HUNGER: &str = "hud/food_full_hunger";
const TIP_FOOD_HALF_HUNGER: &str = "hud/food_half_hunger";

/// The saturation icons of the mod, 7x7 each, named in the mod's GUI atlas.
fn tip_sprite(path: &str) -> String {
    format!("appleskin:gui/atlases/icons/appleskin/gui/{path}")
}

/// The gray a note after a row's icons is drawn in.
const NOTE_COLOR: u32 = 0xFFAA_AAAA;

/// What a food's tooltip shows.
#[derive(Clone, Copy, Debug)]
pub struct FoodTooltipData {
    /// The hunger points the food restores.
    pub nutrition: i32,
    /// The saturation the food adds.
    pub saturation: f32,
    /// Whether the food has a harmful effect, so its icons are the rotten ones.
    pub rotten: bool,
}

impl TooltipComponentData for FoodTooltipData {}

/// The client's half of the food tooltip: it measures itself and draws its two rows.
pub struct ClientFoodTooltip(pub FoodTooltipData);

impl ClientTooltipComponent for ClientFoodTooltip {
    fn height(&self, _font: &dyn TooltipFont) -> i32 {
        ROW_HEIGHT * 2
    }

    fn width(&self, _font: &dyn TooltipFont) -> i32 {
        HUNGER_WIDTH.max(SATURATION_WIDTH)
    }

    fn draw_image(
        &self,
        _font: &dyn TooltipFont,
        x: i32,
        y: i32,
        _width: i32,
        _height: i32,
        draw: &mut dyn DrawContext,
    ) {
        draw_hunger_row(draw, &self.0, x as f32, y as f32);
        draw_saturation_row(draw, &self.0, x as f32, (y + ROW_HEIGHT) as f32);
    }
}

/// The hunger row: a drumstick per 2 points, the half one last, or one icon and "x12" past ten.
fn draw_hunger_row(draw: &mut dyn DrawContext, data: &FoodTooltipData, x: f32, y: f32) {
    let mut bars = (data.nutrition.abs() as f32 / 2.0).ceil() as i32;
    let mut note = None;
    if bars > 10 {
        note = Some(format!("x{}", if data.nutrition < 0 { -bars } else { bars }));
        bars = 1;
    }
    if bars <= 0 {
        return;
    }
    let (full, half) = if data.rotten {
        (TIP_FOOD_FULL_HUNGER, TIP_FOOD_HALF_HUNGER)
    } else {
        (TIP_FOOD_FULL, TIP_FOOD_HALF)
    };
    // Icon `i` (counted from the right) holds points 2i and 2i+1, and the row runs right to left.
    for i in (0..bars).rev() {
        let is_half = note.is_none() && data.nutrition.abs() - 1 == i * 2;
        let _ = draw.sprite(
            if is_half { half } else { full },
            [0.0, 0.0, 9.0, 9.0],
            [x + (bars - 1 - i) as f32 * 9.0, y, 9.0, 9.0],
            None,
        );
    }
    if let Some(note) = note {
        let at = [x + bars as f32 * 9.0 + 1.0, y];
        draw.text_scaled(&note, at, 1.0, NOTE_COLOR, true);
    }
}

/// The saturation row: the mod's 7x7 icons, a gold one for a gain and a red one for a loss.
fn draw_saturation_row(draw: &mut dyn DrawContext, data: &FoodTooltipData, x: f32, y: f32) {
    let amount = data.saturation.abs();
    let mut bars = (amount / 2.0).ceil() as i32;
    let mut note = None;
    if bars > 10 || bars == 0 {
        note = Some(format!("x{}", if data.saturation < 0.0 { -bars } else { bars }));
        bars = 1;
    }
    let tag = if data.saturation >= 0.0 { "gain" } else { "loss" };
    for i in (0..bars).rev() {
        let effective = (amount - (i * 2) as f32) / 2.0;
        let cell = if effective >= 1.0 {
            3
        } else if effective > 0.5 {
            2
        } else if effective > 0.25 {
            1
        } else if effective > 0.0 {
            0
        } else {
            4
        };
        let sprite = tip_sprite(&format!("saturation_{tag}_{cell}"));
        let _ = draw.sprite(
            &sprite,
            [0.0, 0.0, 7.0, 7.0],
            [x + (bars - 1 - i) as f32 * 8.0, y + 1.0, 7.0, 7.0],
            None,
        );
    }
    if let Some(note) = note {
        let at = [x + bars as f32 * 8.0 + 1.0, y];
        draw.text_scaled(&note, at, 1.0, NOTE_COLOR, true);
    }
}

/// The food values of `stack`, None when it is not food or its tooltip is hidden.
pub fn food_of(host: &dyn ClientHost, stack: &ItemStack) -> Option<FoodTooltipData> {
    let resource = ItemResource::of(stack);
    let component = |id: &str| -> Option<mod_api::Tag> {
        ComponentId::new(id).and_then(|id| resource.value(host, &id))
    };
    // `ItemStack.getTooltipImage`: a stack that hides its tooltip shows nothing.
    let hidden = component("minecraft:tooltip_display")
        .and_then(|display| display.get("hide_tooltip").and_then(crate::rules::number))
        .is_some_and(|hidden| hidden != 0.0);
    if hidden {
        return None;
    }
    let parsed = crate::rules::food_from_tags(
        &component("minecraft:food")?,
        component("minecraft:consumable").as_ref(),
    )?;
    Some(FoodTooltipData {
        nutrition: parsed.nutrition,
        saturation: parsed.saturation,
        rotten: parsed
            .effects
            .iter()
            .any(|effect| crate::hud::is_harmful_effect(host, &effect.id)),
    })
}

/// Register the factory that draws the food tooltip.
pub fn register_factories(event: &mut RegisterClientTooltipComponentFactoriesEvent<'_>) {
    event
        .factories
        .register::<FoodTooltipData, ClientFoodTooltip>(|data| ClientFoodTooltip(*data));
}

/// Add the food rows to a food's tooltip, always or while `SHIFT` is held.
pub fn gather_components(host: &dyn ClientHost, event: &mut RenderTooltipGatherComponentsEvent<'_>) {
    let always = crate::setting_on(host, crate::SHOW_FOOD_VALUES_IN_TOOLTIP_ALWAYS);
    let with_shift = crate::setting_on(host, crate::SHOW_FOOD_VALUES_IN_TOOLTIP)
        && host.modifiers().shift();
    if !(always || with_shift) {
        return;
    }
    let Some(data) = food_of(host, event.stack) else {
        return;
    };
    event
        .elements
        .push(TooltipElement::Component(TooltipComponent::custom(data)));
}
