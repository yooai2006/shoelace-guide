import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { NARROW_LENGTH, NODES, SLIDE, THICKNESS, WIDE_LENGTH, steps } from "./tie-choreography.mjs";

const FRAMES = 121;
const QUANTIZATION = 1600;
const SPLINE_SAMPLES = 24;
const SECTION_SAMPLES = 160;
const SOFTENING_PASSES = 6;
const NARROW_HALF_WIDTH = 0.2;
const WIDE_HALF_WIDTH = 0.52;
const NECK_HALF_WIDTH = 0.25;
const TIP_SLOPE = 0.95;
const WIDTH_SOFTENING_PASSES = 10;

const mix = (a, b, t) => a.map((value, axis) => value + (b[axis] - value) * t);
const ease = (t) => t * t * (3 - 2 * t);
const distance = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a) => {
  const size = Math.hypot(...a) || 1;
  return a.map((value) => value / size);
};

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
  const position = blend(blend(a1, a2, 0, k2), blend(a2, a3, k1, k3), k1, k2).slice(0, 3);
  return [...position, ...mix(p1, p2, t).slice(3)];
};

const resample = (points, count, length) => {
  const arcs = [0];
  for (let i = 1; i < points.length; i++) arcs.push(arcs[i - 1] + distance(points[i - 1], points[i]));
  if (length !== undefined && length > arcs.at(-1)) throw new Error(`path ${arcs.at(-1)} is shorter than ${length}`);
  const total = length ?? arcs.at(-1);
  let segment = 0;
  return Array.from({ length: count }, (_, i) => {
    const target = (total * i) / (count - 1);
    while (segment < points.length - 2 && arcs[segment + 1] < target) segment++;
    return mix(points[segment], points[segment + 1], (target - arcs[segment]) / (arcs[segment + 1] - arcs[segment] || 1));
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
    return resample(dense, sectionIndex === sections.length - 1 ? SECTION_SAMPLES * 4 : SECTION_SAMPLES);
  });
};

const poseBetween = (keys, position) => {
  if (keys.length === 1) return keys[0];
  const index = Math.min(Math.floor(position), keys.length - 2);
  const t = position - index;
  const at = (i) => keys[Math.max(0, Math.min(keys.length - 1, i))];
  const [k0, k1, k2, k3] = [at(index - 1), at(index), at(index + 1), at(index + 2)];
  return k1.map((section, s) =>
    section.map((p1, i) =>
      p1.map((v1, axis) => {
        const v2 = k2[s][i][axis];
        if (axis > 2) return v1 + (v2 - v1) * t;
        const slopeIn = index === 0 ? 0 : (v2 - k0[s][i][axis]) / 2;
        const slopeOut = index === keys.length - 2 ? 0 : (k3[s][i][axis] - v1) / 2;
        const [t2, t3] = [t * t, t * t * t];
        return v1 * (2 * t3 - 3 * t2 + 1) + slopeIn * (t3 - 2 * t2 + t) + v2 * (3 * t2 - 2 * t3) + slopeOut * (t3 - t2);
      }),
    ),
  );
};

const soften = (points, passes, from = 1) => {
  let current = points;
  for (let pass = 0; pass < passes; pass++) {
    const previous = current;
    current = previous.map((point, i) =>
      i < from || i === previous.length - 1 ? point : mix(point, mix(previous[i - 1], previous[i + 1], 0.5), 0.5),
    );
  }
  return current;
};

const naturalHalfWidth = (strand, fromTip) => {
  const pointed = fromTip * TIP_SLOPE;
  if (strand === 1) return Math.min(NARROW_HALF_WIDTH, pointed);
  const body = WIDE_HALF_WIDTH - (WIDE_HALF_WIDTH - NECK_HALF_WIDTH) * ease(Math.min(1, Math.max(0, (fromTip - 3) / 7.5)));
  return Math.min(body, pointed);
};

const bandOf = (sections, strand, length) => {
  const points = soften(resample(sections.flatMap((s, i) => (i ? s.slice(1) : s)), NODES, length), SOFTENING_PASSES);
  const spacing = length / (NODES - 1);
  const last = NODES - 1;
  const tangents = points.map((_, i) => {
    const [a, b] = [points[Math.max(0, i - 1)], points[Math.min(last, i + 1)]];
    return unit([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
  });
  const acrosses = soften(points.map((point, i) => unit(cross(tangents[i], point.slice(3, 6)))), SOFTENING_PASSES).map((across, i) => {
    const along = dot(across, tangents[i]);
    return unit(across.map((value, axis) => value - along * tangents[i][axis]));
  });
  const widths = soften(
    points.map((point, i) => {
      const [before, after] = [tangents[Math.max(0, i - 2)], tangents[Math.min(last, i + 2)]];
      const sideways = Math.abs(dot([0, 1, 2].map((axis) => after[axis] - before[axis]), acrosses[i])) / (4 * spacing);
      return [Math.min(point[6], 0.85 / Math.max(sideways, 0.01), WIDE_HALF_WIDTH)];
    }),
    WIDTH_SOFTENING_PASSES,
  ).map(([width], i) => Math.min(width, naturalHalfWidth(strand, (last - i) * spacing)));
  return points.map((point, i) => [...point.slice(0, 3), ...acrosses[i].map((value) => value * widths[i])]);
};

const along = (points, fraction) => {
  const dense = [];
  const waypoints = points.map((point) => [...point, 0, 0, 0, 0]);
  for (let i = 0; i < waypoints.length - 1; i++)
    for (let j = 0; j < SPLINE_SAMPLES; j++) dense.push(centripetal(waypoints, i, j / SPLINE_SAMPLES));
  dense.push(waypoints.at(-1));
  const even = resample(dense, 101);
  const i = Math.min(99, Math.floor(fraction * 100));
  const direction = unit([0, 1, 2].map((axis) => even[i + 1][axis] - even[i][axis]));
  return [...mix(even[i], even[i + 1], fraction * 100 - i).slice(0, 3), ...direction];
};

const positionAt = (keyTimes, eased) => {
  const next = Math.max(1, keyTimes.findIndex((time) => time >= eased));
  return next - 1 + (eased - keyTimes[next - 1]) / (keyTimes[next] - keyTimes[next - 1]);
};

export const bake = () =>
  steps.map((step) => {
    const wide = step.wide.map(sampleSections);
    const narrow = step.narrow.map(sampleSections);
    return Array.from({ length: FRAMES }, (_, frame) => {
      const eased = ease(frame / (FRAMES - 1));
      const slide = step.slides ? SLIDE * (1 - eased) : 0;
      const strands = [
        bandOf(poseBetween(wide, step.keyTimes ? positionAt(step.keyTimes, eased) : eased * (wide.length - 1)), 0, WIDE_LENGTH - slide),
        bandOf(poseBetween(narrow, eased * (narrow.length - 1)), 1, NARROW_LENGTH + slide),
      ];
      const [from, to] = step.view;
      return {
        strands,
        view: [...mix(from.center, to.center, eased), ...mix(from.half, to.half, eased)],
        guide: [step.guides[0].strand, ...along(step.guides[0].points, eased)],
      };
    });
  });

const write = (baked, path) => {
  const header = Buffer.alloc(24);
  header.write("BAND");
  [1, baked.length, FRAMES, NODES].forEach((value, i) => header.writeUInt32LE(value, 4 + 4 * i));
  header.writeFloatLE(THICKNESS, 20);
  const frames = baked.flat();
  const staging = Float32Array.from(frames.flatMap(({ view, guide }) => [...view, ...guide]));
  const values = Int16Array.from(frames.flatMap(({ strands }) => strands.flat(2)), (value) =>
    Math.max(-32767, Math.min(32767, Math.round(value * QUANTIZATION))),
  );
  writeFileSync(path, Buffer.concat([header, Buffer.from(staging.buffer), Buffer.from(values.buffer)]));
};

if (process.argv[1] === fileURLToPath(import.meta.url))
  write(bake(), fileURLToPath(new URL("../assets/four-in-hand.bin", import.meta.url)));
