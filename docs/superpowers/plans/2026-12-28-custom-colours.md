# Custom Colours Implementation Plan

**Goal:** any colour for accent, background and text; settings backup; no official updates.
**Architecture:** `Palette::own` applies chosen colours after `Palette::new`; `state::palette` is the one place that builds a palette from the settings. The picker is three ordinary sliders, so the keyboard and screen readers work as they do elsewhere.
**Spec:** ../specs/2026-12-28-custom-colours-design.md

## Global constraints
- No new dependencies. Logic in `core`/`shapes` with a test. Every new text in all 15 catalogs.
- Nothing runs while nothing happens: no new timers.

## Review focus
- Black, white or grey chosen: the hue slider must keep its place.
- A half-typed or wrong hex value: the old colour stays.
- "As in Windows" accent: leaving the untouched hex field must not reset it.
- White background on the dark theme: text and cards stay visible.
- Restoring a picture or a foreign TOML file: refused, settings unchanged.

## Tasks
- [x] 1. `Palette::own(accent, background, text, strength)`, `Color::ink`, `Palette::hard_to_read`; `Look.background`, `Look.text`, `Look::dark`; tests.
- [x] 2. `Paint`, `Field::Colour`, `Slide::Colour`, picker rows, picking from the screen, hex field; pictures.
- [x] 3. `Config::restore`, save and open dialogs, two rows under General; tests.
- [x] 4. `update::OFFICIAL = false` at every way into updating.
- [x] 5. Translations, fmt, clippy, tests, pictures in dark, light, tr and de, release build, idle processor time.
