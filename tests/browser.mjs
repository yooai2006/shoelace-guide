import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";

const WEB_ROOT = fileURLToPath(new URL("../web/", import.meta.url));
const CAPTURE_ROOT = fileURLToPath(new URL("../captures/", import.meta.url));
const PHONE = { width: 390, height: 844, deviceScaleFactor: 2, mobile: true };
const SMALL_PHONE = { width: 360, height: 640, deviceScaleFactor: 2, mobile: true };
const LANDSCAPE_PHONE = { width: 844, height: 390, deviceScaleFactor: 2, mobile: true };
const DESKTOP = { width: 1280, height: 800, deviceScaleFactor: 1, mobile: false };
const TYPES = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".wasm": "application/wasm" };
const MINIMUM_FPS = 30;
const KNOTS = { standard: 7, berluti: 9, "four-in-hand": 7 };
const KNOT_BUTTONS = { berluti: "벌루티", "four-in-hand": "넥타이" };
const mode = process.argv[2] ?? "all";

const server = createServer((request, response) => {
  const { pathname } = new URL(request.url, "http://localhost");
  const path = normalize(decodeURIComponent(pathname === "/" ? "/index.html" : pathname));
  try {
    const body = readFileSync(join(WEB_ROOT, path));
    response.writeHead(200, { "content-type": TYPES[extname(path)] ?? "application/octet-stream" });
    response.end(body);
  } catch {
    response.writeHead(path === "/favicon.ico" ? 204 : 404).end();
  }
});
await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
const origin = `http://127.0.0.1:${server.address().port}/`;

const profile = mkdtempSync(join(tmpdir(), "lace-chrome-"));
const chrome = spawn("google-chrome", [
  "--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`,
  "--use-angle=gl-egl", "--ignore-gpu-blocklist", "--no-first-run", "about:blank",
]);
const endpoint = await new Promise((resolve, reject) => {
  let log = "";
  chrome.stderr.on("data", (chunk) => {
    log += chunk;
    const match = log.match(/ws:\/\/\S+/);
    if (match) resolve(match[0]);
  });
  chrome.on("exit", () => reject(new Error(log)));
});
const socket = new WebSocket(endpoint);
await new Promise((resolve) => socket.addEventListener("open", resolve));
let lastId = 0;
const pending = new Map();
const problems = [];
socket.addEventListener("message", ({ data }) => {
  const message = JSON.parse(data);
  if (message.id) {
    const { resolve, reject } = pending.get(message.id);
    pending.delete(message.id);
    if (message.error) reject(new Error(message.error.message));
    else resolve(message.result);
  } else if (message.method === "Runtime.exceptionThrown") problems.push(message.params.exceptionDetails.exception?.description);
  else if (message.method === "Runtime.consoleAPICalled" && ["error", "warning"].includes(message.params.type))
    problems.push(message.params.args.map((arg) => arg.value ?? arg.description).join(" "));
});
const send = (method, params = {}, sessionId) =>
  new Promise((resolve, reject) => {
    pending.set(++lastId, { resolve, reject });
    socket.send(JSON.stringify({ id: lastId, method, params, sessionId }));
  });

const openPage = async (viewport, features = []) => {
  const { targetId } = await send("Target.createTarget", { url: "about:blank", newWindow: true });
  const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
  const call = (method, params) => send(method, params, sessionId);
  await call("Runtime.enable");
  await call("Page.enable");
  await call("Emulation.setDeviceMetricsOverride", viewport);
  await call("Emulation.setEmulatedMedia", { features });
  await call("Emulation.setFocusEmulationEnabled", { enabled: true });
  const evaluate = async (expression) => {
    const { result, exceptionDetails } = await call("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    return result.value;
  };
  const waitFor = async (expression, timeout = 25000) => {
    const deadline = Date.now() + timeout;
    while (!(await evaluate(expression))) {
      if (Date.now() > deadline) throw new Error(`timeout: ${expression}; ${problems.join("; ")}`);
      await new Promise((resolve) => setTimeout(resolve, 50));
    }
  };
  const visit = async (query = "") => {
    await call("Page.navigate", { url: "about:blank" });
    await call("Page.navigate", { url: origin + query });
    await waitFor(`document.documentElement?.dataset.ready === "1"`);
  };
  const capture = async (name) => {
    const { data } = await call("Page.captureScreenshot", { format: "png" });
    writeFileSync(join(CAPTURE_ROOT, `${name}.png`), Buffer.from(data, "base64"));
  };
  const press = async (key, code, keyCode) => {
    for (const type of ["keyDown", "keyUp"]) await call("Input.dispatchKeyEvent", { type, key, code, windowsVirtualKeyCode: keyCode });
  };
  return { evaluate, waitFor, visit, capture, press, close: () => send("Target.closeTarget", { targetId }) };
};

const root = "document.documentElement.dataset";
const button = (label) => `[...document.querySelectorAll("button")].find((b) => b.textContent.trim().startsWith("${label}"))`;

const captureAll = async (jobs) => {
  const waiting = [...jobs];
  const worker = async () => {
    const page = await openPage(PHONE);
    for (let job = waiting.shift(); job; job = waiting.shift()) {
      await page.visit(job[1]);
      await page.capture(job[0]);
    }
    await page.close();
  };
  await Promise.all([worker(), worker(), worker()]);
};

const checks = {
  async captures() {
    mkdirSync(CAPTURE_ROOT, { recursive: true });
    const jobs = [];
    for (const [knot, steps] of Object.entries(KNOTS))
      for (let step = 1; step <= steps; step++)
        for (const [label, t] of [["start", 0.02], ["middle", 0.5], ["end", 1]])
          jobs.push([`${knot}-${step}-${label}`, `?knot=${knot}&step=${step}&t=${t}`]);
    await captureAll(jobs);
    for (const [name, viewport] of [["desktop", DESKTOP], ["small", SMALL_PHONE]]) {
      const page = await openPage(viewport);
      for (const knot of ["standard", "four-in-hand"]) {
        await page.visit(`?knot=${knot}&step=7&t=1`);
        await page.capture(`${name}-${knot}-end`);
      }
      await page.close();
    }
    console.log(`captures: ${jobs.length} phone + 4 extra`);
  },

  async sweep() {
    mkdirSync(CAPTURE_ROOT, { recursive: true });
    const jobs = [];
    for (let step = 1; step <= KNOTS["four-in-hand"]; step++)
      for (let tenth = 1; tenth <= 9; tenth++)
        jobs.push([`sweep-${step}-${tenth}`, `?knot=four-in-hand&step=${step}&t=${tenth / 10}`]);
    await captureAll(jobs);
    console.log(`sweep: ${jobs.length} captures`);
  },

  async controls() {
    const page = await openPage(PHONE);
    await page.visit();
    assert.equal(await page.evaluate(`${root}.knot`), "standard");
    assert.equal(await page.evaluate(`${root}.step`), "1");
    assert.equal(await page.evaluate(`${button("이전")}.disabled`), true);
    await page.waitFor(`${root}.state === "paused"`);
    await new Promise((resolve) => setTimeout(resolve, 700));
    assert.equal(await page.evaluate(`${root}.step`), "1", "must not advance by itself");
    for (const [knot, steps] of Object.entries(KNOTS)) {
      if (KNOT_BUTTONS[knot]) {
        await page.evaluate(`${button(KNOT_BUTTONS[knot])}.click()`);
        await page.waitFor(`${root}.knot === "${knot}" && ${root}.step === "1" && ${root}.state === "playing"`);
        assert.ok((await page.evaluate("location.search")).includes(`knot=${knot}`));
      }
      assert.equal(await page.evaluate(`document.querySelectorAll("#dots li").length`), steps);
      assert.equal(await page.evaluate(`document.querySelectorAll('[aria-pressed="true"]').length`), 1);
      for (let step = 2; step <= steps; step++) {
        await page.evaluate(`${button("다음")}.click()`);
        await page.waitFor(`${root}.step === "${step}" && ${root}.state === "playing"`);
      }
      assert.equal(await page.evaluate(`${button("다음")}.disabled`), true);
    }
    await page.waitFor(`${root}.state === "paused"`);
    await page.evaluate(`${button("다시")}.click()`);
    await page.waitFor(`${root}.state === "playing"`);
    await page.evaluate(`${button("이전")}.click()`);
    await page.waitFor(`${root}.step === "6"`);
    await page.press("ArrowLeft", "ArrowLeft", 37);
    await page.waitFor(`${root}.step === "5"`);
    await page.press("ArrowRight", "ArrowRight", 39);
    await page.waitFor(`${root}.step === "6"`);
    for (const viewport of [PHONE, SMALL_PHONE, LANDSCAPE_PHONE, DESKTOP]) {
      const sized = await openPage(viewport);
      await sized.visit("?knot=berluti&step=7&t=1");
      const layout = await sized.evaluate(`({
        overflowX: document.documentElement.scrollWidth - innerWidth,
        overflowY: document.documentElement.scrollHeight - innerHeight,
        heights: [...document.querySelectorAll("button")].map((b) => b.getBoundingClientRect()).filter((r) => r.width > 60).map((r) => r.height),
        lowest: Math.max(...[...document.querySelectorAll("button")].map((b) => b.getBoundingClientRect().bottom)) - innerHeight,
      })`);
      assert.ok(layout.overflowX <= 0 && layout.overflowY <= 0 && layout.lowest <= 0, JSON.stringify(layout));
      assert.ok(layout.heights.length === 6 && layout.heights.every((height) => height >= 44), JSON.stringify(layout));
      await sized.close();
    }
    const calm = await openPage(PHONE, [{ name: "prefers-reduced-motion", value: "reduce" }]);
    await calm.visit();
    assert.equal(await calm.evaluate(`${root}.state`), "paused");
    await calm.close();
    await page.close();
    console.log("controls: ok");
  },

  async switching() {
    const page = await openPage(PHONE);
    await page.visit("?knot=unknown&step=99&t=1");
    assert.equal(await page.evaluate(`${root}.knot`), "standard");
    assert.equal(await page.evaluate(`${root}.step`), "7");
    const downloads = () => page.evaluate(`performance.getEntriesByType("resource").map((entry) => entry.name.split("/").pop()).filter((name) => name.endsWith(".bin"))`);
    assert.deepEqual(await downloads(), ["standard.bin"]);
    const names = ["벌루티", "넥타이", "기본", "넥타이", "벌루티", "기본"];
    await page.evaluate(names.map((name) => `${button(name)}.click()`).join(";"));
    await page.waitFor(`${root}.knot === "standard" && ${root}.state === "paused" && ${root}.step === "1"`);
    await new Promise((resolve) => setTimeout(resolve, 1500));
    assert.equal(await page.evaluate(`${root}.knot`), "standard", "a late download must not replace the current choice");
    assert.equal(await page.evaluate(`document.querySelectorAll("#dots li").length`), KNOTS.standard);
    await page.visit("?knot=berluti&step=1&t=1");
    await page.evaluate(`window.realFetch = fetch; window.fetch = () => Promise.reject(new Error("offline")); console.error = () => {}; ${button("기본")}.click()`);
    await page.waitFor(`!document.querySelector("#notice").hidden`);
    await page.evaluate(`window.fetch = window.realFetch; ${button("기본")}.click()`);
    await page.waitFor(`document.querySelector("#notice").hidden && ${root}.knot === "standard" && ${root}.state === "playing"`);
    await page.close();
    console.log("switching: ok");
  },

  async playing() {
    mkdirSync(CAPTURE_ROOT, { recursive: true });
    const page = await openPage(PHONE);
    for (const [knot, step] of [["standard", 1], ["standard", 4], ["standard", 6], ["standard", 7], ["berluti", 7], ["berluti", 8], ["berluti", 9], ...[1, 2, 3, 4, 5, 6, 7].map((step) => ["four-in-hand", step])]) {
      await page.visit(`?knot=${knot}&step=${step}`);
      await page.waitFor(`${root}.state === "playing"`);
      await new Promise((resolve) => setTimeout(resolve, 900));
      await page.capture(`playing-${knot}-${step}`);
    }
    await page.close();
    console.log("playing: 14 captures");
  },

  async speed() {
    const page = await openPage(PHONE);
    await page.visit();
    const renderer = await page.evaluate(`(() => { const gl = document.createElement("canvas").getContext("webgl2"); return gl.getParameter(gl.getExtension("WEBGL_debug_renderer_info").UNMASKED_RENDERER_WEBGL); })()`);
    const results = [];
    for (const [knot, step] of [["standard", 1], ["standard", 4], ["standard", 7], ["berluti", 8], ["berluti", 9], ["four-in-hand", 3], ["four-in-hand", 5], ["four-in-hand", 7]]) {
      await page.visit(`?knot=${knot}&step=${step}&t=1`);
      await page.evaluate(`${button("다시")}.click()`);
      await page.waitFor(`${root}.state === "playing"`);
      await page.waitFor(`${root}.state === "paused"`);
      const times = await page.evaluate("Array.from(window.__frameTimes)");
      results.push({ knot, step, fps: +(1000 / (times.reduce((sum, value) => sum + value, 0) / times.length)).toFixed(1), frames: times.length });
    }
    console.log("speed:", renderer, JSON.stringify(results));
    const mean = results.reduce((sum, { fps }) => sum + fps, 0) / results.length;
    assert.ok(mean >= MINIMUM_FPS, `mean ${mean.toFixed(1)} fps is below ${MINIMUM_FPS}`);
    await page.close();
  },
};

let failed = false;
for (const [name, check] of Object.entries(checks)) {
  if (mode !== "all" && mode !== name) continue;
  try {
    await check();
  } catch (error) {
    failed = true;
    console.error(`${name}: FAILED ${error.message}`);
  }
}
if (problems.length) {
  failed = true;
  console.error("page problems:", [...new Set(problems)].slice(0, 5));
}
const chromeExited = new Promise((resolve) => chrome.on("exit", resolve));
await send("Browser.close").catch(() => {});
await chromeExited;
server.close();
rmSync(profile, { recursive: true, force: true, maxRetries: 5 });
process.exit(failed ? 1 : 0);
