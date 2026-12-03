# Changelog

## 1.2.0 — Quality and packaging

Release: [v1.2.0-sunrise.1](https://github.com/ejux/appleskin_sunrise/releases/tag/v1.2.0-sunrise.1)

- Added **41 unit tests**: Java `Random` replay, the estimated-health loop, food component parsing
  (nutrition, saturation, always-eat, harmful effects, Regeneration), icon offsets and shaking, the
  vanilla-server estimate, and the displayed saturation/exhaustion choice.
- Extracted `food_from_tags`, `advance_track`, `saturation_from` and `exhaustion_from` as pure
  helpers so the core rules are tested without a game host.
- Fixed the server-side sync map growing for players who log out; `player_logged_out` now removes
  the entry as `player_logged_in` already did.
- Denied `unsafe` code at the crate root.
- Added `page.toml` and the manifest's `license` so the mod can be listed in the launcher's
  Discover page.
- Reworked the README for a one-step launcher install, a quality summary and a fuller AI
  disclosure.

## 1.1.0 — Sunrise port

Release: [v1.1.0-sunrise.1](https://github.com/ejux/appleskin_sunrise/releases/tag/v1.1.0-sunrise.1)

- Ported AppleSkin from Xileon-exe's Horizon port to a **native Rust Sunrise mod**.
- Added the saturation overlay, exhaustion underlay, held-food preview, estimated-health overlay,
  off-hand support and vanilla-style HUD icon animation matching.
- Added hunger and saturation rows to food tooltips, with always-on and `SHIFT` modes.
- Added the F3 food line and the optional client/server food-state sync.
- Replaced Horizon runtime sprites with a Sunrise GUI atlas, shipped textures and 22 language files.
- Added a rewritten README, development guide, notices, and AI-assistance disclosure.

The port follows AppleSkin's original behaviour and Xileon-exe's Horizon implementation. See
[`NOTICE.md`](NOTICE.md) for attribution.
