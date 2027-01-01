# Cat — JavaScript port 🐈

Browser edition for people who prefer JavaScript. It reuses the original 72-frame animation resources and runs at 10 FPS. Press **M** to switch modes and **Q/Esc** to stop.

Run a local static server from this directory (for example `python -m http.server 8000`) and open `index.html`. Browser modules cannot fetch local files directly from `file://`.


## Runtime and memory status

Install a JavaScript runtime/browser from its official vendor distribution; this edition is intended for ordinary browsers and desktop testing. Browser engines have substantial runtime/heap overhead and this port is **not** a 1 KiB RAM profile. A future constrained JavaScript runtime would need its own target, engine download instructions and measured heap/stack report. See ../../MEMORY.md for the common accounting rules.


## Actual implementation and limitations

The browser source is `RES/WORK/cat.js`; `index.html` is only the page shell. The script fetches both original text assets, validates that each has 72 frames, updates the `#cat` element at 10 FPS, and handles M/Q/Esc keyboard input.

From the repository root:

```sh
cd PORTS/ESP/JS
python3 -m http.server 8000
```

Then open `http://localhost:8000/` in a browser. The browser's module loader fetches the animation files, so opening the page directly with `file://` is not supported.

This is a browser frontend, not an ESP8266/ESP32 firmware port. Browser engine memory is outside the 1 KiB constrained profile.


## Browser diagnostics

The browser cannot silently create or overwrite a local file. It persists the `CRUSH.log` text in localStorage and provides an **Export CRUSH.log** control to download a text file. If browser storage is disabled, errors are sent to the developer console instead.
