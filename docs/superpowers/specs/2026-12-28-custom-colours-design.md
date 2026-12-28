# Any colour, settings backup, no official updates

**Why:** the owner wants to choose every colour of the interface, not one of ten, and to carry the program and its settings over a reinstall of Windows on a USB stick.

## What it does
- Settings > Appearance: accent, background and text each take any colour, by sliders (hue, saturation, lightness), by `#rrggbb`, or picked from the screen. "Automatic" gives each back.
- The search box of Start and of the clipboard and the text in it take colours too, with a sample beside the settings. Without a text colour of their own, text and caret turn black or white where they would be lost.
- The caret of every text field has a colour of its own, or follows the accent.
- Six well-known colour schemes set all of them at once. Colours somebody put together stay one click away (`look.mine`).
- A chosen colour is used as it is, on either theme. Cards, lines and dimmer texts follow from background and text. A note appears when the colours are hard to read together; nothing is corrected silently, but one button does it and keeps the former colours.
- Whether cards are light or dark follows the chosen background, because white cards on a white background would vanish.
- Settings, to-dos and events can be saved to a file and restored from one. Lists are added to those that are there. A file that is not ours changes nothing.
- Autostart that points to a file that is gone is set to the running program.
- This build neither looks for official releases nor offers them: one would replace these changes.

## Approaches
1. **Extend the Appearance page and `Palette` (chosen).** Every view already takes its colours from `Palette`.
2. A separate colour program: a second thing to install and keep in step.
3. Editing `config.toml` by hand: works for the accent today, but shows nothing while choosing.

## Not included
Separate colours per island, naming and saving several sets, own colours for good/warning/bad, moving the stash.

## Added later: profiles, shape, transparency
- `look.profiles`: colours kept under a name. The row to save them shows only while the colours in use are neither ready-made nor kept.
- Everything is 1.5 times rounder than designed (`ROUND` in the painter). The owner tried four shapes and kept this one.
- `bar.spacing` replaces the constants `GAP` and `MARGIN`; the strip kept free for the bar follows it.
- "Tint" is now "Transparency", turned around and down to 0.1. A chosen *wallpaper* glass also works when Windows shows no transparency.
- Only their own button closes the settings. Other panels, games and videos take their place for a while (`Shown::settings`); file dialogs and the colour picker too (`make_room`).
- A button on the bar opens the settings. An older file gets it once (`bar.settings_offered`).
- A hidden bar comes the moment the pointer touches the edge, without the 30 ms it used to wait.
