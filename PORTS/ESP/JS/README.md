# Cat — JavaScript port 🐈

Browser edition for people who prefer JavaScript. It reuses the original 72-frame animation resources and runs at 10 FPS. Press **M** to switch modes and **Q/Esc** to stop.

Run a local static server from this directory (for example `python -m http.server 8000`) and open `index.html`. Browser modules cannot fetch local files directly from `file://`.


## Runtime and memory status

Install a JavaScript runtime/browser from its official vendor distribution; this edition is intended for ordinary browsers and desktop testing. Browser engines have substantial runtime/heap overhead and this port is **not** a 1 KiB RAM profile. A future constrained JavaScript runtime would need its own target, engine download instructions and measured heap/stack report. See ../../MEMORY.md for the common accounting rules.
