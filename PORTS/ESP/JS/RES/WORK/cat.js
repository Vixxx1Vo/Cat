// Cat JavaScript edition — browser/Node-compatible ASCII player.
const FRAME_MS = 100;
const separator = "\n---FRAME---\n";
async function load(path) {
  const response = await fetch(path);
  if (!response.ok) throw new Error(`Cannot load ${path}: ${response.status}`);
  return (await response.text()).trimEnd().split(separator);
}
const main = await load("./RES/TEXT/3Df.txt");
const mini = await load("./RES/TEXT/3Df2.txt");
if (main.length !== 72 || mini.length !== 72) throw new Error("Cat animation must contain 72 frames per mode");
const screen = document.querySelector("#cat");
let frames = main, index = 0;
let mode = "MAIN";
function draw() { screen.textContent = frames[index] + `\\n\\n${mode} · 10 FPS · [M] mode · [Q] stop`; index = (index + 1) % frames.length; }
const timer = setInterval(draw, FRAME_MS); draw();
addEventListener("keydown", event => {
  if (event.key.toLowerCase() === "m") { frames = frames === main ? mini : main; mode = frames === main ? "MAIN" : "MINI"; index = 0; draw(); }
  if (event.key.toLowerCase() === "q" || event.key === "Escape") { clearInterval(timer); screen.textContent = "CAT stopped"; }
});
