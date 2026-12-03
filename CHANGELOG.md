# Changelog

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
