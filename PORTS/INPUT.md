# Cat portable input model

Frontends translate platform-specific events into logical actions. The animation engine should not depend on a particular keyboard, button layout or GPIO pin.

| Action | Meaning | Typical desktop key | Typical physical control |
|---|---|---|---|
| `UP` | Previous menu item | Up arrow / W | D-pad up / Volume Up where permitted |
| `DOWN` | Next menu item | Down arrow / S | D-pad down / Volume Down where permitted |
| `SELECT` | Confirm / switch mode | Enter / Space | Center / OK / A |
| `BACK` | Return to menu | Backspace | Back / B |
| `QUIT` | Exit | Q / Esc | Configurable long press |
| `NEXT` | Next animation mode | Right arrow / D | Configurable action key |

These are logical actions, not fixed hardware wiring. Every concrete port must list the actual mapping and any limitations.

## Desktop terminals

The Rust desktop frontend retains `std` and `crossterm`. Its current implementation polls for Esc, Q or q to quit. The startup menu selects Main or Mini using 0/1 or their text names. Arrow-key menu navigation and WASD are part of the shared input model but are not yet implemented in the current Rust frontend.

A terminal without raw-key support may need a line-input fallback.

## Phones with hardware keys

Volume keys may map to `UP`/`DOWN` only when the application has permission and the OS does not reserve the event. Provide a visible touch/keyboard fallback; not all phones expose programmable volume events.

## Embedded and vintage systems

Prefer built-in buttons, D-pad, encoder, joystick, keypad, keyboard matrix or serial terminal. With one button, short press can mean `SELECT`/`NEXT` and long press `BACK`/`QUIT`; document debounce timing and the exact physical control.

Current examples:
- ESP32-S3 M5Stack StickS3 prototype: Button A switches Main/Mini; Button B stops playback.
- Browser edition: M switches mode; Q/Esc stops playback.


## Two-stage startup configuration

The embedded menu has two strictly separated stages. First choose animation: **0 Main** or **1 Mini**, then confirm with Enter. Next choose the Cat RAM ceiling: **0 = 1024 KB (1 MiB)** or **1 = 24 KB**, then confirm. C changes the highlighted choice; after a stage is confirmed, C returns to the preceding stage so an earlier choice can be corrected. Enter confirms, Q exits, and R starts only after both stages are confirmed. The footer is a solid strip with inverse-color control labels.

StickS3 Button A maps to Enter/start and Button B maps to C/back; serial input accepts C, Enter, Q and R. Numeric 0/1 input sets the active stage's choice.

## Small terminals and errors

A 10-column × 20-row terminal must use Mini or a clipped/line-streamed renderer. Below 50 columns, show a compact error code and one-line summary; at 50 columns or wider, show the full diagnostic. Persist diagnostics to `CRUSH.log` when writable storage is available.
