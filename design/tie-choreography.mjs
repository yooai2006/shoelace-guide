export const THICKNESS = 0.05;
export const NODES = 220;
export const WIDE_LENGTH = 12.6;
export const NARROW_LENGTH = 6.2;
export const SLIDE = 2.6;

const FRONT = [0, 0, 1];
const BACK = [0, 0, -1];
const LEFT = [-1, 0, 0];
const RIGHT = [1, 0, 0];
const UP = [0, 1, 0];
const DOWN = [0, -1, 0];
const OPEN = 9;

const at = (position, facing = FRONT, widest = OPEN) => [...position, ...facing, widest];

const wideCollar = [at([1.12, 3.75, -0.12]), at([1.08, 3.3, 0.02]), at([0.86, 2.5, 0.06])];
const narrowCollar = [at([-1.12, 3.75, -0.12]), at([-1.08, 3.3, 0.02]), at([-0.86, 2.5, 0])];

const narrowApart = [narrowCollar, [at([-0.66, 1.4, 0]), at([-0.7, 0.4, 0]), at([-0.72, -1.2, 0]), at([-0.72, -14, 0])]];
const narrowCentered = [narrowCollar, [at([-0.22, 1.35, 0]), at([-0.04, 0.6, 0]), at([0, -1.2, 0]), at([0, -14, 0])]];

const wideApart = [wideCollar, [at([0.7, 1.4, 0.14]), at([0.76, 0.4, 0.2]), at([0.8, -1.2, 0.2]), at([0.8, -14, 0.2])]];
const wideSwinging = [wideCollar, [at([0.45, 1.6, 0.16]), at([0.2, 0.5, 0.24]), at([0, -1.2, 0.35]), at([-0.2, -14, 0.35])]];
const firstCross = [at([0.36, 1.6, 0.15]), at([0.02, 1.08, 0.17], FRONT, 0.27)];
const wideCrossed = [wideCollar, [...firstCross, at([-0.4, 0.72, 0.18], FRONT, 0.36)], [at([-0.75, 0.35, 0.18]), at([-1.15, -0.9, 0.15]), at([-1.25, -14, 0.15])]];

const firstWrap = [...firstCross, at([-0.36, 0.84, 0.12], [-0.5, 0, 0.85], 0.26), at([-0.5, 0.73, 0.0], LEFT, 0.26)];
const wideFolding = [wideCollar, firstWrap, [at([-0.62, 0.35, -0.1], [-0.6, 0, -0.8]), at([-0.95, -0.7, -0.15], BACK), at([-1.05, -14, -0.15], BACK)]];
const wideBehindNarrow = [wideCollar, firstWrap, [at([-0.36, 0.5, -0.14], BACK, 0.3), at([0, -0.7, -0.17], BACK), at([0.05, -14, -0.17], BACK)]];
const behindPass = [at([-0.36, 0.64, -0.13], BACK, 0.26), at([0.05, 0.6, -0.15], BACK, 0.27)];
const wideAtRight = [wideCollar, firstWrap, behindPass, [at([0.65, 0.5, -0.12], BACK, 0.34), at([1.15, -0.5, -0.05], BACK), at([1.3, -14, 0], BACK)]];

const secondFold = [...behindPass, at([0.46, 0.66, -0.1], [0.5, 0, -0.85], 0.27), at([0.62, 0.72, 0.1], RIGHT, 0.28)];
const wideComingForward = [wideCollar, firstWrap, secondFold, [at([0.72, 0.4, 0.3], [0.6, 0, 0.8]), at([1, -0.7, 0.42]), at([1.1, -14, 0.42])]];
const wideInFront = [wideCollar, firstWrap, secondFold, [at([0.42, 0.55, 0.36], FRONT, 0.32), at([0, -0.6, 0.42]), at([-0.1, -14, 0.42])]];
const frontPass = [at([0.46, 0.78, 0.36], [0.5, 0, 0.85], 0.29), at([0.02, 0.85, 0.44], FRONT, 0.31)];
const wideAtLeft = [wideCollar, firstWrap, secondFold, [...frontPass, at([-0.7, 0.68, 0.36], FRONT, 0.36), at([-1.25, -0.4, 0.3]), at([-1.35, -14, 0.3])]];

const risingBehind = [
  at([-0.05, 0.2, -0.32], BACK, 0.4),
  at([0, 1.2, -0.31], BACK, 0.3),
  at([0, 1.9, -0.26], BACK, 0.27),
  at([0, 2.3, -0.16], [0, 0.3, -0.95], 0.27),
  at([0, 2.8, 0.25], [0, 0.6, -0.8], 0.32),
  at([0, 4.2, 0.9], [0, 0.3, -0.95]),
  at([0, 14, 1.4], BACK),
];
const thirdFold = [...frontPass, at([-0.58, 0.8, 0.35], [-0.5, 0, 0.85], 0.3), at([-0.78, 0.8, 0.02], LEFT, 0.3)];
const wideHangingLoop = (bottom) => [
  wideCollar,
  firstWrap,
  secondFold,
  [...frontPass, at([-0.7, 0.68, 0.36], FRONT, 0.36), at([-1.25, -0.4, 0.3])],
  [at([-1.35, bottom + 0.8, 0.14]), at([-1.1, bottom, -0.18], DOWN, 0.42), at([-0.6, bottom + 0.8, -0.34], BACK, 0.42), ...risingBehind.slice(0, 2)],
  risingBehind.slice(2),
];
const wideStillHanging = [
  wideCollar,
  firstWrap,
  secondFold,
  [...frontPass, at([-0.7, 0.68, 0.36], FRONT, 0.36), at([-1.25, -0.4, 0.3])],
  [at([-1.35, -14, 0.3]), at([-1.35, -15, 0.3])],
  [at([-1.35, -16, 0.3], BACK), at([-1.35, -17, 0.3], BACK)],
];
const wideSmallLoop = [
  wideCollar,
  firstWrap,
  secondFold,
  [...frontPass, at([-0.7, 0.72, 0.33], [-0.4, 0, 0.9], 0.3), at([-1.0, 0.62, 0.04], [-0.98, -0.2, 0], 0.3)],
  [at([-0.74, 0.66, -0.26], [-0.4, 0, -0.9], 0.28), at([-0.4, 0.82, -0.34], BACK, 0.27), at([-0.1, 1.1, -0.34], BACK, 0.27)],
  risingBehind.slice(2),
];
const secondBehind = [at([-0.5, 0.86, -0.24], [-0.5, 0, -0.85], 0.28), at([-0.12, 1.25, -0.31], BACK, 0.27)];
const wideUpThrough = [
  wideCollar,
  firstWrap,
  secondFold,
  thirdFold,
  [...secondBehind, at([0, 1.65, -0.29], BACK, 0.26)],
  risingBehind.slice(2),
];

const downThroughFrontLoop = [
  [at([0, 2.2, 0.75], FRONT, 0.4), at([0, 1.55, 0.36], FRONT, 0.27), at([0.02, 0.85, 0.3], FRONT, 0.25), at([0, 0.45, 0.29], FRONT, 0.25)],
  [at([0, 0.1, 0.3], FRONT, 0.34), at([0, -1, 0.36]), at([0, -14, 0.36])],
];
const wideBendingOver = [
  wideCollar,
  firstWrap,
  secondFold,
  thirdFold,
  [...secondBehind, at([0, 1.65, -0.29], BACK, 0.26), ...risingBehind.slice(2, 4)],
  [at([0, 2.8, 0.27], [0, 0.6, -0.8], 0.32), at([0, 4.2, 0.72], [0, 0.3, -0.95]), at([0, 5.6, 0.95], BACK), at([0, 6, 1.25], UP), at([0, 5.5, 1.55])],
  ...downThroughFrontLoop,
];
const wideFoldedOver = [
  wideCollar,
  firstWrap,
  secondFold,
  thirdFold,
  [...secondBehind, at([0, 1.65, -0.29], BACK, 0.26), at([0, 2.0, -0.22], BACK, 0.26)],
  [at([0, 2.55, 0.2], [0, 0.6, -0.8], 0.28), at([0, 2.95, 0.5], [0, 0.5, -0.85], 0.4), at([0, 3.1, 0.75], UP), at([0, 2.8, 1.05])],
  ...downThroughFrontLoop,
];
const wideStillRaised = [
  wideCollar,
  firstWrap,
  secondFold,
  thirdFold,
  [...secondBehind, at([0, 1.65, -0.29], BACK, 0.26), ...risingBehind.slice(2, 4)],
  risingBehind.slice(4),
  [at([0, 15, 1.4]), at([0, 16, 1.4])],
  [at([0, 17, 1.4]), at([0, 18, 1.4])],
];
const wideThreaded = [
  wideCollar,
  firstWrap,
  secondFold,
  thirdFold,
  [...secondBehind, at([0, 1.65, -0.29], BACK, 0.26), at([0, 2.1, -0.22], BACK, 0.23)],
  [at([0, 2.36, -0.08], [0, 0.7, -0.7], 0.22), at([0, 2.43, 0.08], UP, 0.22), at([0, 2.34, 0.24], [0, 0.6, 0.8], 0.23)],
  [at([0, 1.9, 0.32], FRONT, 0.26), at([0, 1.4, 0.32], FRONT, 0.26), at([0.02, 0.85, 0.3], FRONT, 0.25), at([0, 0.45, 0.29], FRONT, 0.25)], [at([0, 0.1, 0.3], FRONT, 0.34), at([0, -1, 0.36]), at([0, -14, 0.36])],
];
const wideTight = [
  [at([0.8, 3.85, -0.16]), at([0.7, 3.55, -0.06], FRONT, 0.2), at([0.52, 3.22, -0.02], FRONT, 0.16)],
  [at([0.24, 2.95, 0.07], FRONT, 0.16), at([0.02, 2.74, 0.12], FRONT, 0.17), at([-0.28, 2.58, 0.09], [-0.5, 0, 0.85], 0.19), at([-0.39, 2.54, -0.02], LEFT, 0.18)],
  [at([-0.26, 2.52, -0.12], BACK, 0.19), at([0.02, 2.52, -0.14], BACK, 0.19), at([0.32, 2.54, -0.12], [0.5, -0.15, -0.85], 0.2), at([0.5, 2.57, 0.12], [0.92, -0.38, 0], 0.29)],
  [at([0.35, 2.64, 0.34], [0.5, -0.15, 0.85], 0.41), at([0, 2.66, 0.41], FRONT, 0.42), at([-0.36, 2.66, 0.33], [-0.5, -0.15, 0.85], 0.4), at([-0.5, 2.62, 0.12], [-0.92, -0.38, 0], 0.29)],
  [at([-0.36, 2.68, -0.23], [-0.5, 0, -0.85], 0.21), at([-0.1, 2.82, -0.26], BACK, 0.18), at([0, 3.02, -0.24], BACK, 0.14), at([0, 3.14, -0.18], BACK, 0.14)],
  [at([0, 3.24, -0.05], [0, 0.7, -0.7], 0.14), at([0, 3.26, 0.08], UP, 0.14), at([0, 3.2, 0.2], [0, 0.6, 0.8], 0.15)],
  [at([0, 3.02, 0.26], FRONT, 0.17), at([0, 2.86, 0.26], FRONT, 0.18), at([0, 2.62, 0.26], FRONT, 0.21), at([0, 2.24, 0.24], FRONT, 0.27)],
  [at([0, 1.95, 0.25], FRONT, 0.37), at([0, 1, 0.28]), at([0, -14, 0.28])],
];
const narrowTight = [
  [at([-0.8, 3.85, -0.16]), at([-0.7, 3.55, -0.06], FRONT, 0.2), at([-0.52, 3.22, -0.03], FRONT, 0.16)],
  [at([-0.18, 2.94, -0.02], FRONT, 0.13), at([0, 2.68, -0.02], FRONT, 0.12), at([0, 1.6, 0]), at([0, -14, 0])],
];

const wholeTie = { center: [0, -2.7], half: [2.2, 6.9] };
const chest = { center: [0, 0.75], half: [2.15, 2.85] };
const upperChest = { center: [0, 1.4], half: [2.1, 3.1] };
const finished = { center: [0, 0.2], half: [1.9, 4] };

const joinedAfter = (kept) => (sections) => [...sections.slice(0, kept), sections.slice(kept).flat()];

export const steps = [
  {
    wide: [wideApart],
    narrow: [narrowApart],
    slides: true,
    view: [wholeTie, wholeTie],
    guides: [{ strand: 0, points: [[1.35, 0.6, 0.3], [1.35, -2.6, 0.3]] }],
  },
  {
    wide: [wideApart, wideSwinging, wideCrossed].map(joinedAfter(1)),
    narrow: [narrowApart, narrowCentered, narrowCentered],
    view: [wholeTie, chest],
    guides: [{ strand: 0, points: [[1.1, 0.2, 0.5], [0, 0.1, 0.5], [-1.5, 0.2, 0.5]] }],
  },
  {
    wide: [wideCrossed, wideFolding, wideBehindNarrow, wideAtRight].map(joinedAfter(2)),
    narrow: [narrowCentered],
    view: [chest, chest],
    guides: [{ strand: 0, points: [[-1.5, 0, 0.3], [0, -0.9, 0.3], [1.6, 0.1, 0.3]] }],
  },
  {
    wide: [wideAtRight, wideComingForward, wideInFront, wideAtLeft],
    narrow: [narrowCentered],
    view: [chest, chest],
    guides: [{ strand: 0, points: [[1.5, 0.1, 0.6], [0.2, -0.2, 0.6], [-1.6, 0.4, 0.6]] }],
  },
  {
    wide: [wideStillHanging, wideHangingLoop(-3.5), wideHangingLoop(-1.4), wideSmallLoop, wideUpThrough],
    keyTimes: [0, 0.12, 0.45, 0.75, 1],
    narrow: [narrowCentered],
    view: [chest, upperChest],
    guides: [{ strand: 0, points: [[-1.45, -0.4, 0.4], [-1.1, -1.5, 0.4], [-0.4, -0.6, 0.4], [0, 1.2, 0.4], [0, 3.3, 0.6]] }],
  },
  {
    wide: [wideStillRaised, wideBendingOver, wideFoldedOver, wideThreaded],
    keyTimes: [0, 0.16, 0.68, 1],
    narrow: [narrowCentered],
    view: [upperChest, chest],
    guides: [{ strand: 0, points: [[0, 3.5, 0.9], [0, 1.6, 0.9], [0, -0.7, 0.6]] }],
  },
  {
    wide: [wideThreaded, wideTight],
    narrow: [narrowCentered, narrowTight],
    view: [chest, finished],
    guides: [{ strand: 1, points: [[0.95, 0.9, 0.5], [0.95, 2.6, 0.5]] }],
  },
];
