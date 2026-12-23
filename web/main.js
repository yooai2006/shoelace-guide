import { defaultKnot, knots } from "./knots.js";

const stepDurationMs = 3000;
const keyStepDurationMs = 5000;
const qualityKey = "playbackQualityLevel";
const laceClasses = { 파랑: "blue", 노랑: "yellow" };
const loadFailureMessage = "화면을 불러오지 못했어요. 새로고침해 주세요.";

const element = (id) => document.getElementById(id);
const canvas = element("scene");
const buttons = { previous: element("previous"), replay: element("replay"), next: element("next") };
const root = document.documentElement;
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
const query = new URLSearchParams(location.search);
const motionDownloads = new Map();

let knot = Object.hasOwn(knots, query.get("knot")) ? query.get("knot") : defaultKnot;
let step = 1;
let stillProgress = query.has("t") ? Number(query.get("t")) || 0 : null;
let viewer;
let shownKnot = null;
let latestSelection = 0;
let moduleLoading;
let frameRequest = 0;
let previousFrameTime = null;
window.__frameTimes = [];

const steps = () => knots[knot].steps;
const clampStep = (value) => Math.min(Math.max(value, 1), steps().length);
const isSceneReady = () => shownKnot === knot;

function span(className, text) {
  const node = document.createElement("span");
  node.className = className;
  node.textContent = text;
  return node;
}

function renderPanel() {
  const { caption, isKey } = steps()[step - 1];
  const words = caption
    .split(/(파랑|노랑)/)
    .map((part) => (laceClasses[part] ? span(`lace ${laceClasses[part]}`, part) : part));
  const badge = isKey ? [span("key", "핵심")] : [];
  element("caption").replaceChildren(...badge, ...words);
  const dots = element("dots");
  if (dots.children.length !== steps().length) {
    dots.replaceChildren(...steps().map(() => document.createElement("li")));
  }
  [...dots.children].forEach((dot, index) => dot.classList.toggle("current", index === step - 1));
  buttons.previous.disabled = step === 1;
  buttons.next.disabled = step === steps().length;
  root.dataset.step = String(step);
}

function renderKnotChoice() {
  for (const button of element("knots").children) {
    button.setAttribute("aria-pressed", String(button.dataset.knot === knot));
  }
  root.dataset.knot = knot;
}

function tick(now) {
  frameRequest = 0;
  if (previousFrameTime !== null) window.__frameTimes.push(now - previousFrameTime);
  const playing = viewer.advance(now);
  previousFrameTime = playing ? now : null;
  root.dataset.state = playing ? "playing" : "paused";
  root.dataset.ready = "1";
  sessionStorage.setItem(qualityKey, viewer.quality_level());
  if (playing) requestFrame();
}

function requestFrame() {
  if (!frameRequest) frameRequest = requestAnimationFrame(tick);
}

function stopFrames() {
  cancelAnimationFrame(frameRequest);
  frameRequest = 0;
  previousFrameTime = null;
}

function play() {
  if (!isSceneReady()) return;
  window.__frameTimes = [];
  previousFrameTime = null;
  viewer.play(step, steps()[step - 1].isKey ? keyStepDurationMs : stepDurationMs);
  root.dataset.state = "playing";
  requestFrame();
}

function showStill(progress) {
  if (!isSceneReady()) return;
  previousFrameTime = null;
  viewer.show(step, progress);
  root.dataset.state = "paused";
  requestFrame();
}

function animateStep() {
  if (reducedMotion.matches) showStill(1);
  else play();
}

function open(nextStep) {
  step = clampStep(nextStep);
  stillProgress = null;
  renderPanel();
  animateStep();
}

function downloadMotion(name) {
  if (!motionDownloads.has(name)) {
    const download = fetch(`./pkg/${name}.bin`).then(async (response) => {
      if (!response.ok) throw new Error(`${name}.bin ${response.status}`);
      return new Uint8Array(await response.arrayBuffer());
    });
    download.catch(() => motionDownloads.delete(name));
    motionDownloads.set(name, download);
  }
  return motionDownloads.get(name);
}

function loadModule() {
  moduleLoading ??= import("./pkg/berluti.js").then(async (module) => {
    await module.default();
    return module;
  });
  moduleLoading.catch(() => (moduleLoading = undefined));
  return moduleLoading;
}

function resizeScene() {
  viewer.resize(canvas.clientWidth, canvas.clientHeight, devicePixelRatio);
}

function createViewer(Viewer, motion) {
  viewer = new Viewer(canvas, motion);
  viewer.restore_quality_level(Number(sessionStorage.getItem(qualityKey)) || 0);
  resizeScene();
  new ResizeObserver(() => {
    resizeScene();
    if (!isSceneReady()) return;
    if (root.dataset.ready) viewer.draw();
    else requestFrame();
  }).observe(canvas);
}

function fail(message) {
  const notice = element("notice");
  notice.textContent = message;
  notice.hidden = false;
}

async function showSelectedKnot() {
  const selection = ++latestSelection;
  const name = knot;
  stopFrames();
  shownKnot = null;
  canvas.style.visibility = "hidden";
  element("notice").hidden = true;
  root.dataset.state = "loading";
  try {
    const [{ Viewer }, motion] = await Promise.all([loadModule(), downloadMotion(name)]);
    if (selection !== latestSelection) return;
    if (viewer) viewer.replace_motion(motion);
    else createViewer(Viewer, motion);
  } catch (error) {
    if (selection !== latestSelection) return;
    console.error(error);
    root.dataset.state = "paused";
    fail(loadFailureMessage);
    return;
  }
  shownKnot = name;
  canvas.style.visibility = "";
  if (stillProgress === null) animateStep();
  else showStill(stillProgress);
}

function selectKnot(name) {
  if (name === knot && isSceneReady()) return;
  if (name !== knot) {
    knot = name;
    step = 1;
    stillProgress = null;
    const address = new URL(location.href);
    address.searchParams.set("knot", name);
    address.searchParams.delete("step");
    address.searchParams.delete("t");
    history.replaceState(history.state, "", address);
    renderKnotChoice();
    renderPanel();
  }
  showSelectedKnot();
}

const actions = {
  previous: () => step > 1 && open(step - 1),
  next: () => step < steps().length && open(step + 1),
  replay: play,
};

for (const [name, button] of Object.entries(buttons)) button.addEventListener("click", actions[name]);

addEventListener("keydown", (event) => {
  if (event.ctrlKey || event.metaKey || event.altKey) return;
  const action = { ArrowLeft: "previous", ArrowRight: "next", KeyR: "replay" }[event.code];
  if (!action) return;
  event.preventDefault();
  actions[action]();
});

element("knots").replaceChildren(
  ...Object.entries(knots).map(([name, { name: label }]) => {
    const button = document.createElement("button");
    button.type = "button";
    button.dataset.knot = name;
    button.textContent = label;
    button.addEventListener("click", () => selectKnot(name));
    return button;
  }),
);

step = clampStep(Math.trunc(Number(query.get("step"))) || 1);
renderKnotChoice();
renderPanel();

if (canvas.cloneNode().getContext("webgl2")) showSelectedKnot();
else fail("이 브라우저는 WebGL2를 지원하지 않아요.");
