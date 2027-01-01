// Cat browser frontend. Browser storage cannot silently create an arbitrary local file;
// the CRUSH.log text is persisted in localStorage and can be exported by the user.
const FRAME_MS = 100;
const SEP = "\n---FRAME---\n";
const LOG_KEY = "CRUSH.log";
const RUN_KEY = "CAT.RUN";
const screen = document.querySelector("#cat");
const exportButton = document.querySelector("#export-log");
let stopped = false;
let timer = null;

function storageGet(key) {
  try { return localStorage.getItem(key); } catch (_) { return null; }
}
function storageSet(key, value) {
  try { localStorage.setItem(key, value); return true; } catch (_) { return false; }
}
function storageRemove(key) {
  try { localStorage.removeItem(key); } catch (_) {}
}
function log(message) {
  const old = storageGet(LOG_KEY) || "";
  const next = (old + new Date().toISOString() + " " + message + "\n").slice(-16384);
  if (!storageSet(LOG_KEY, next)) console.error("CRUSH.log storage unavailable:", message);
}
function exportLog() {
  const blob = new Blob([storageGet(LOG_KEY) || ""], { type: "text/plain" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url; a.download = "CRUSH.log"; a.click();
  URL.revokeObjectURL(url);
}
if (exportButton) exportButton.addEventListener("click", exportLog);
if (storageGet(RUN_KEY) === "1") log("Previous browser session ended unexpectedly.");
storageSet(RUN_KEY, "1");
log("Browser session started.");
addEventListener("error", event => log("ERROR: " + (event.message || "unknown browser error")));
addEventListener("unhandledrejection", event => log("PROMISE: " + String(event.reason)));

async function load(path) {
  const response = await fetch(path);
  if (!response.ok) throw new Error("Cannot load " + path + ": HTTP " + response.status);
  const frames = (await response.text()).trimEnd().split(SEP);
  if (frames.length !== 72) throw new Error(path + " has " + frames.length + " frames; expected 72");
  return frames;
}
function stop() {
  stopped = true;
  if (timer !== null) clearInterval(timer);
  storageRemove(RUN_KEY);
  screen.textContent = "CAT stopped";
}
try {
  const main = await load("./RES/TEXT/3Df.txt");
  const mini = await load("./RES/TEXT/3Df2.txt");
  let frames = main, index = 0, mode = "MAIN";
  function draw() {
    screen.textContent = frames[index] + "\n\n" + mode + " · 10 FPS · [M] mode · [Q] stop";
    index = (index + 1) % frames.length;
  }
  timer = setInterval(draw, FRAME_MS);
  draw();
  addEventListener("keydown", event => {
    if (event.key.toLowerCase() === "m") {
      frames = frames === main ? mini : main;
      mode = frames === main ? "MAIN" : "MINI";
      index = 0; draw();
    }
    if (event.key.toLowerCase() === "q" || event.key === "Escape") stop();
  });
} catch (error) {
  log("FATAL: " + String(error));
  console.error(error);
  const wide = Math.floor((screen.clientWidth || innerWidth) / 7) >= 50;
  screen.textContent = wide ? "CAT ERROR\n" + String(error) : "CAT ERROR: resource unavailable";
  localStorage.removeItem(RUN_KEY);
  stopped = true;
}
