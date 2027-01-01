# Cat portable input model

All frontends map platform controls to these logical actions:

| Action | Meaning | Typical keyboard | Typical physical controls |
|---|---|---|---|
| UP | Previous menu item | Up arrow / W | Volume Up / D-pad up |
| DOWN | Next menu item | Down arrow / S | Volume Down / D-pad down |
| SELECT | Confirm / switch mode | Enter / Space | Center / OK / A |
| BACK | Return to menu | Backspace | Back / B |
| QUIT | Exit | Q / Esc | Configurable long press |
| NEXT | Next animation mode | Right arrow / D | Side/action key |

These are logical actions, not fixed hardware wiring. Document actual mappings and do not hijack OS-reserved keys without consent.

## Desktop terminals

Keep std and crossterm support in the Rust desktop frontend. Provide arrows, Enter, Esc, Q and optional WASD. A terminal without raw-key support may fall back to line input.

## Phones with hardware keys

Volume keys may map to UP/DOWN only when the application has permission and the OS does not reserve the event. Provide a visible touch/keyboard fallback; not all phones expose programmable volume events.

## Embedded and vintage systems

Prefer built-in buttons, D-pad, encoder, joystick, keypad, keyboard matrix or serial terminal. With one button, short press can mean SELECT/NEXT and long press BACK/QUIT; document debounce timing.
