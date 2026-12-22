const captions = [
  "파랑과 노랑을 엇걸어 한 번 묶어요",
  "파랑 끈으로 고리를 만들어요",
  "노랑 끈을 고리 뒤로 넘겨요",
  "노랑 끈을 고리 앞으로 감아요",
  "노랑 끈을 가운데 구멍에 넣어요",
  "노랑을 뒤로 빼 오른쪽 고리 완성",
  "파랑 고리를 감아 구멍 뒤로 넣어요",
  "파랑 고리를 앞으로 빼 왼쪽으로",
  "파랑·노랑 고리를 당겨 조여요",
];
const keySteps = [7, 8];
const qualityKey = "playbackQualityLevel";
const laceClasses = { 파랑: "blue", 노랑: "yellow" };

const element = (id) => document.getElementById(id);
const canvas = element("scene");
const buttons = { previous: element("previous"), replay: element("replay"), next: element("next") };
const root = document.documentElement;
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");

let viewer;
let step = 1;
let frameRequest = 0;
let previousFrameTime = null;
window.__frameTimes = [];

function span(className, text) {
  const node = document.createElement("span");
  node.className = className;
  node.textContent = text;
  return node;
}

function renderPanel() {
  const words = captions[step - 1]
    .split(/(파랑|노랑)/)
    .map((part) => (laceClasses[part] ? span(`lace ${laceClasses[part]}`, part) : part));
  const badge = keySteps.includes(step) ? [span("key", "핵심")] : [];
  element("caption").replaceChildren(...badge, ...words);
  [...element("dots").children].forEach((dot, index) => dot.classList.toggle("current", index === step - 1));
  buttons.previous.disabled = step === 1;
  buttons.next.disabled = step === captions.length;
  root.dataset.step = String(step);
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

function play() {
  window.__frameTimes = [];
  previousFrameTime = null;
  viewer.play(step);
  root.dataset.state = "playing";
  requestFrame();
}

function showStill(progress) {
  previousFrameTime = null;
  viewer.show(step, progress);
  root.dataset.state = "paused";
  requestFrame();
}

function open(nextStep) {
  step = Math.min(Math.max(nextStep, 1), captions.length);
  renderPanel();
  if (!viewer) return;
  if (reducedMotion.matches) showStill(1);
  else play();
}

const actions = {
  previous: () => step > 1 && open(step - 1),
  next: () => step < captions.length && open(step + 1),
  replay: () => viewer && play(),
};

for (const [name, button] of Object.entries(buttons)) button.addEventListener("click", actions[name]);

addEventListener("keydown", (event) => {
  if (event.ctrlKey || event.metaKey || event.altKey) return;
  const action = { ArrowLeft: "previous", ArrowRight: "next", KeyR: "replay" }[event.code];
  if (!action) return;
  event.preventDefault();
  actions[action]();
});

function fail(message) {
  const notice = element("notice");
  notice.textContent = message;
  notice.hidden = false;
}

async function start() {
  const query = new URLSearchParams(location.search);
  step = Math.min(Math.max(Math.trunc(Number(query.get("step"))) || 1, 1), captions.length);
  renderPanel();
  if (!canvas.cloneNode().getContext("webgl2")) {
    fail("이 브라우저는 WebGL2를 지원하지 않아요.");
    return;
  }
  const { default: init, Viewer } = await import("./pkg/berluti.js");
  const [, response] = await Promise.all([init(), fetch("./pkg/motion.bin")]);
  if (!response.ok) throw new Error(`motion.bin ${response.status}`);
  viewer = new Viewer(canvas, new Uint8Array(await response.arrayBuffer()));
  viewer.restore_quality_level(Number(sessionStorage.getItem(qualityKey)) || 0);

  new ResizeObserver(() => {
    viewer.resize(canvas.clientWidth, canvas.clientHeight, devicePixelRatio);
    if (root.dataset.ready) viewer.draw();
    else requestFrame();
  }).observe(canvas);
  viewer.resize(canvas.clientWidth, canvas.clientHeight, devicePixelRatio);


  if (query.has("t")) showStill(Number(query.get("t")) || 0);
  else open(step);
}

start().catch((error) => {
  console.error(error);
  fail("화면을 불러오지 못했어요. 새로고침해 주세요.");
});
