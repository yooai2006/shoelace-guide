import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";
import { LACE_LENGTH, NODES, RADIUS, firstPose, knots, morphs } from "./choreography.mjs";

const FRAMES = 121;
const SECTION_SAMPLES = 90;
const SPLINE_SAMPLES = 24;
const QUANTIZATION = 1600;
const CLEARANCE = 2 * RADIUS * 1.03;
const NEIGHBOUR_ARC = 0.34;
const LOOP_SOFTENING_REACH = 16;
const TIGHTEN_ITERATIONS = 3000;
const RELAX_PASSES = 60;
const HEAD_NODES = 220;
const PAIR_MARGIN = 0.12;
const PAIR_REFRESH = 4;
const SHORT_LACE = 1.25;
const TAIL_SOFTENING_PASSES = 240;
const TAIL_TOP = -0.6;
const VISIBLE_LACE = 5.6;

const distance = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
const mix = (a, b, t) => a.map((value, axis) => value + (b[axis] - value) * t);
const ease = (t) => t * t * (3 - 2 * t);

const centripetal = (points, index, t) => {
  const p1 = points[index];
  const p2 = points[index + 1];
  const p0 = points[index - 1] ?? mix(p1, p2, -1);
  const p3 = points[index + 2] ?? mix(p2, p1, -1);
  const k1 = Math.sqrt(distance(p0, p1));
  const k2 = k1 + Math.sqrt(distance(p1, p2));
  const k3 = k2 + Math.sqrt(distance(p2, p3));
  const k = k1 + (k2 - k1) * t;
  const blend = (a, b, from, to) => mix(a, b, (k - from) / (to - from));
  const a1 = blend(p0, p1, 0, k1);
  const a2 = blend(p1, p2, k1, k2);
  const a3 = blend(p2, p3, k2, k3);
  return blend(blend(a1, a2, 0, k2), blend(a2, a3, k1, k3), k1, k2);
};

const arcLengths = (points) => {
  const lengths = [0];
  for (let i = 1; i < points.length; i++) lengths.push(lengths[i - 1] + distance(points[i - 1], points[i]));
  return lengths;
};

const resample = (points, count, length) => {
  const arcs = arcLengths(points);
  const total = Math.min(length ?? arcs.at(-1), arcs.at(-1));
  let segment = 0;
  return Array.from({ length: count }, (_, i) => {
    const target = (total * i) / (count - 1);
    while (segment < points.length - 2 && arcs[segment + 1] < target) segment++;
    return mix(points[segment], points[segment + 1], (target - arcs[segment]) / (arcs[segment + 1] - arcs[segment]));
  });
};

const sampleSections = (sections) => {
  const waypoints = sections.flat();
  let first = 0;
  return sections.map((section, sectionIndex) => {
    const last = sectionIndex === sections.length - 1 ? waypoints.length - 1 : first + section.length;
    const dense = [];
    for (let i = first; i < last; i++)
      for (let j = 0; j < SPLINE_SAMPLES; j++) dense.push(centripetal(waypoints, i, j / SPLINE_SAMPLES));
    dense.push(waypoints[last]);
    first = last;
    return resample(dense, sectionIndex === 0 ? 200 : SECTION_SAMPLES * 2);
  });
};

const extendEnd = (points) => {
  const [before, end] = points.slice(-2);
  return [...points, mix(before, end, 1 + LACE_LENGTH / distance(before, end))];
};

const joinSections = (sections) => sections.flatMap((section, i) => (i ? section.slice(1) : section));

const smoothKey = (keys, position) => {
  const index = Math.min(Math.floor(position), keys.length - 2);
  const t = position - index;
  if (keys.length === 2) return keys[0].map((section, s) => section.map((point, i) => mix(point, keys[1][s][i], t)));
  const at = (i) => keys[Math.max(0, Math.min(keys.length - 1, i))];
  const [k0, k1, k2, k3] = [at(index - 1), at(index), at(index + 1), at(index + 2)];
  const t2 = t * t;
  const t3 = t2 * t;
  return k1.map((section, s) =>
    section.map((p1, i) =>
      p1.map((v1, axis) => {
        const v0 = k0[s][i][axis];
        const v2 = k2[s][i][axis];
        const v3 = k3[s][i][axis];
        const m1 = index === 0 ? 0 : (v2 - v0) / 2;
        const m2 = index === keys.length - 2 ? 0 : (v3 - v1) / 2;
        return v1 * (2 * t3 - 3 * t2 + 1) + m1 * (t3 - 2 * t2 + t) + v2 * (3 * t2 - 2 * t3) + m2 * (t3 - t2);
      }),
    ),
  );
};

const soften = (lace, passes) => {
  for (let pass = 0; pass < passes; pass++) {
    const previous = lace.map((point) => [...point]);
    for (let i = 5; i < lace.length - 1; i++) lace[i] = mix(previous[i], mix(previous[i - 1], previous[i + 1], 0.5), 0.5);
  }
  return lace;
};

const softenTail = (lace) => {
  const tailStart = lace.findLastIndex((point) => point[1] > TAIL_TOP);
  for (let pass = 0; pass < TAIL_SOFTENING_PASSES; pass++) {
    const previous = lace.map((point) => [...point]);
    for (let i = tailStart; i < lace.length - 1; i++) lace[i] = mix(previous[i], mix(previous[i - 1], previous[i + 1], 0.5), 0.5);
  }
  return lace;
};

const resolveOverlaps = (laces) => {
  const movable = laces.flatMap((lace) => lace.map((point, i) => i > 5 && point[1] > -3));
  let pairs = [];
  for (let pass = 0; pass < RELAX_PASSES; pass++) {
    const before = laces.map((lace) => lace.map((point) => [...point]));
    if (pass % PAIR_REFRESH === 0) pairs = nearbyPairs(laces);
    if (!separate(laces, movable, pairs)) break;
    laces.forEach((lace, index) => {
      const shifts = lace.map((point, i) => point.map((value, axis) => value - before[index][i][axis]));
      for (let i = 6; i < lace.length - 3; i++)
        for (let axis = 0; axis < 3; axis++) {
          let sum = 0;
          for (let k = -2; k <= 2; k++) sum += shifts[i + k][axis];
          lace[i][axis] = before[index][i][axis] + sum / 4;
        }
    });
  }
  return laces;
};

const morphStep = (keys) => {
  const laces = ["blue", "yellow"].map((lace) => keys.map((key) => sampleSections(key[lace])));
  return Array.from({ length: FRAMES }, (_, frame) => {
    const position = ease(frame / (FRAMES - 1)) * (keys.length - 1);
    return resolveOverlaps(
      laces.map((lace) => soften(resample(extendEnd(joinSections(smoothKey(lace, position))), NODES, LACE_LENGTH), 8)),
    );
  });
};

const feedLaces = () => {
  const paths = [firstPose.blue, firstPose.yellow].map((sections) => extendEnd(joinSections(sampleSections(sections))));
  return Array.from({ length: FRAMES }, (_, frame) => {
    const t = frame / (FRAMES - 1);
    const shown = SHORT_LACE * (VISIBLE_LACE / SHORT_LACE) ** Math.min(1, t / 0.7);
    const length = shown * (LACE_LENGTH / VISIBLE_LACE) ** Math.max(0, (t - 0.7) / 0.3);
    const laces = paths.map((path) => resample(path, NODES, length));
    return resolveOverlaps(laces.map((lace) => soften(lace, Math.round(8 * t))));
  });
};

const nearbyPairs = (laces) => {
  const nodes = laces.flat();
  const split = laces[0].length;
  const reach = CLEARANCE + PAIR_MARGIN;
  const spacing = laces.map((lace) => distance(lace[60], lace[61]));
  const pairs = [];
  for (let i = 0; i < nodes.length; i++)
    for (let j = i + 1; j < nodes.length; j++) {
      if (Math.abs(nodes[i][0] - nodes[j][0]) > reach || Math.abs(nodes[i][1] - nodes[j][1]) > reach) continue;
      const sameLace = i < split === j < split;
      if (sameLace && (j - i) * spacing[i < split ? 0 : 1] < NEIGHBOUR_ARC) continue;
      if (distance(nodes[i], nodes[j]) < reach) pairs.push([i, j]);
    }
  return pairs;
};

const separate = (laces, movable, pairs) => {
  const nodes = laces.flat();
  const pushes = nodes.map(() => [0, 0, 0]);
  let overlapping = false;
  for (const [i, j] of pairs) {
    const gap = distance(nodes[i], nodes[j]);
    if (gap >= CLEARANCE) continue;
    overlapping = true;
    const force = ((CLEARANCE - gap) / gap) * 0.3;
    for (let axis = 0; axis < 3; axis++) {
      const push = (nodes[i][axis] - nodes[j][axis]) * force;
      pushes[i][axis] += push;
      pushes[j][axis] -= push;
    }
  }
  nodes.forEach((node, i) => {
    if (!movable[i]) return;
    const size = Math.hypot(...pushes[i]);
    const limit = size > RADIUS * 0.3 ? (RADIUS * 0.3) / size : 1;
    for (let axis = 0; axis < 3; axis++) node[axis] += pushes[i][axis] * limit;
  });
  return overlapping;
};

const redistribute = (lace, pinned) => {
  const anchors = [0, ...pinned, lace.length - 1];
  const result = [lace[0]];
  for (let i = 1; i < anchors.length; i++) {
    const [from, to] = [anchors[i - 1], anchors[i]];
    if (to > from) result.push(...resample(lace.slice(from, to + 1), to - from + 1).slice(1));
  }
  return result;
};

const softenLoop = (head, apex, passes) => {
  const softened = head.map((point) => [...point]);
  for (let pass = 0; pass < passes; pass++) {
    const previous = softened.map((point) => [...point]);
    for (let i = apex - LOOP_SOFTENING_REACH; i <= apex + LOOP_SOFTENING_REACH; i++)
      softened[i] = mix(previous[i], mix(previous[i - 1], previous[i + 1], 0.5), 0.5);
  }
  return softened;
};

const tightenStep = (start, loopSofteningPasses) => {
  const outline = start.map((lace, index) => {
    const side = index ? 1 : -1;
    const tailStart = lace.findIndex((point, i) => i > 60 && point[1] < -2.4);
    const head = resample(lace.slice(0, tailStart + 1), HEAD_NODES);
    const apex = head.reduce((best, point, i) => (side * point[0] > side * head[best][0] && point[1] > 0.6 ? i : best), 20);
    return { head, apex, rest: lace.slice(tailStart + 1) };
  });
  const goals = [
    { apex: [-1.85, 0.3, 0.15], opening: 0.3 },
    { apex: [1.85, 0.3, 0], opening: 0.3 },
  ];
  const capture = (pull) =>
    outline.map(({ head, apex, rest }) =>
      resample(
        [...softenLoop(head, apex, Math.round(loopSofteningPasses * pull)), ...rest, [rest.at(-1)[0], -30, rest.at(-1)[2]]],
        NODES,
        LACE_LENGTH,
      ),
    );
  const captureAt = Array.from({ length: FRAMES }, (_, frame) =>
    Math.round((frame / (FRAMES - 1)) ** 2.2 * TIGHTEN_ITERATIONS),
  );
  const history = new Map([[0, capture(0)]]);
  const half = 6;
  const initial = outline.map(({ head, apex }) => head.slice(apex - half, apex + half + 1).map((p) => [...p]));
  const movable = outline.flatMap(({ head, apex }) =>
    head.map((_, i) => i > 6 && i < head.length - 1 && Math.abs(i - apex) > half),
  );
  let pairs = [];
  for (let iteration = 1; iteration <= TIGHTEN_ITERATIONS; iteration++) {
    const pull = ease(Math.min(1, iteration / (TIGHTEN_ITERATIONS * 0.7)));
    outline.forEach((lace, index) => {
      const side = index ? 1 : -1;
      for (let i = -half; i <= half; i++) {
        const angle = (i / half) * 1.7;
        const direction = initial[index][0][1] > initial[index][2 * half][1] ? -1 : 1;
        const goal = [
          goals[index].apex[0] - side * goals[index].opening * (1 - Math.cos(angle)),
          goals[index].apex[1] + direction * goals[index].opening * Math.sin(angle),
          goals[index].apex[2],
        ];
        lace.head[lace.apex + i] = mix(initial[index][i + half], goal, pull);
      }
      const previous = lace.head.map((p) => [...p]);
      for (let i = 7; i < lace.head.length - 1; i++) {
        if (Math.abs(i - lace.apex) <= half) continue;
        for (let axis = 0; axis < 3; axis++)
          lace.head[i][axis] += 0.4 * ((previous[i - 1][axis] + previous[i + 1][axis]) / 2 - previous[i][axis]);
      }
      lace.head = redistribute(lace.head, [6, lace.apex - half, lace.apex + half]);
    });
    const heads = outline.map(({ head }) => head);
    if (iteration % PAIR_REFRESH === 1) pairs = nearbyPairs(heads);
    for (let pass = 0; pass < 6; pass++) separate(heads, movable, pairs);
    if (captureAt.includes(iteration)) history.set(iteration, capture(pull));
  }
  return captureAt.map((iteration, frame) => {
    const laces = history.get(iteration).map((lace) => lace.map((point) => [...point]));
    const softened = laces.map((lace) => softenTail(lace.map((point) => [...point])));
    const amount = ease(Math.min(1, frame / (FRAMES * 0.4)));
    return resolveOverlaps(laces.map((lace, index) => lace.map((point, i) => mix(point, softened[index][i], amount))));
  });
};

const bakeInWorker = (task) =>
  new Promise((resolve, reject) => {
    const worker = new Worker(new URL(import.meta.url), { workerData: task });
    worker.once("message", resolve);
    worker.once("error", reject);
  });

const bakeSharedSteps = async () => {
  const steps = [];
  const waiting = [7, 2, 6, 3, 5, 4, 1, 0];
  const runNext = async () => {
    for (let step = waiting.shift(); step !== undefined; step = waiting.shift()) steps[step] = await bakeInWorker({ step });
  };
  await Promise.all([runNext(), runNext(), runNext()]);
  return steps;
};

const finishKnot = async (sharedSteps, { morphCount, loopSofteningPasses }) => {
  const steps = sharedSteps.slice(0, morphCount + 1).map((frames) => [...frames]);
  steps.push(await bakeInWorker({ tightenFrom: steps.at(-1).at(-1), loopSofteningPasses }));
  for (let step = 1; step < steps.length; step++) steps[step][0] = steps[step - 1].at(-1);
  return steps;
};

const write = (steps, path) => {
  const header = Buffer.alloc(24);
  header.write("LACE");
  [1, steps.length, FRAMES, NODES].forEach((value, i) => header.writeUInt32LE(value, 4 + 4 * i));
  header.writeFloatLE(RADIUS, 20);
  const limit = 32767;
  const values = Int16Array.from(steps.flat(4), (value) =>
    Math.max(-limit, Math.min(limit, Math.round(value * QUANTIZATION))),
  );
  writeFileSync(path, Buffer.concat([header, Buffer.from(values.buffer)]));
};

const bakeAll = async () => {
  const sharedSteps = await bakeSharedSteps();
  await Promise.all(
    Object.entries(knots).map(async ([name, knot]) =>
      write(await finishKnot(sharedSteps, knot), fileURLToPath(new URL(`../assets/${name}.bin`, import.meta.url))),
    ),
  );
};

const runTask = ({ step, tightenFrom, loopSofteningPasses }) => {
  if (tightenFrom) return tightenStep(tightenFrom, loopSofteningPasses);
  return step === 0 ? feedLaces() : morphStep(morphs[step - 1]);
};

if (isMainThread) await bakeAll();
else parentPort.postMessage(runTask(workerData));
