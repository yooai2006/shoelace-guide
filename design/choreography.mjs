export const RADIUS = 0.075;
export const NODES = 340;
export const LACE_LENGTH = 19.5;

const HELIX_AXIS_Y = 0.35;
const HELIX_AMPLITUDE = 0.1;

const helix = (fromX, side) =>
  Array.from({ length: 13 }, (_, i) => {
    const progress = i / 12;
    const x = fromX + (0 - 2 * fromX) * progress;
    const angle = Math.PI * 3 * (fromX < 0 ? progress : 1 - progress);
    return [
      x,
      HELIX_AXIS_Y - side * HELIX_AMPLITUDE * Math.cos(angle),
      side * HELIX_AMPLITUDE * Math.sin(angle),
    ];
  });

const blueStart = [[-1, 0, -0.75], [-1, 0.01, -0.4], [-0.95, 0.05, -0.1], [-0.72, 0.16, 0.02], ...helix(-0.45, 1)];
const yellowStart = [[1, 0, -0.75], [1, 0.01, -0.4], [0.95, 0.05, -0.1], [0.72, 0.16, 0.02], ...helix(0.45, -1)];

const tail = (...points) => [...points, [points.at(-1)[0], -14, points.at(-1)[2]]];

const blueRestingTail = [[[0.8, 0.52, 0.02], [1.3, 0.35, 0.05], [1.75, -0.2, 0.05]], tail([1.95, -1, 0.05])];
const yellowRestingTail = [[[-0.8, 0.52, 0.02], [-1.3, 0.35, 0.05], [-1.75, -0.2, 0.05]], tail([-1.95, -1, 0.05])];

const blueTail = tail([0.75, 1.55, 0], [1.3, 1.15, 0.02], [1.9, 0.6, 0.05], [2.15, -0.1, 0.05], [2.2, -1, 0.05]);
const blueBase = [[0.7, 0.6, 0], [0.75, 0.9, 0], [0.55, 1.25, 0], [0.1, 1.6, 0]];
const blueOpenLoop = [
  blueBase,
  [[-0.4, 1.95, 0], [-0.9, 2.3, 0], [-1.05, 2.62, 0]],
  [[-0.75, 2.8, 0], [-0.3, 2.5, 0], [0.2, 2.05, 0]],
  blueTail,
];

const yellowRiser = [[-0.65, 0.7, 0], [-0.65, 1.1, -0.02], [-0.4, 1.5, -0.15], [0.05, 1.8, -0.2]];
const yellowWrap = [...yellowRiser, [0.45, 1.95, -0.15], [0.74, 1.87, 0.03], [0.72, 1.6, 0.2], [0.45, 1.38, 0.22]];
const yellowFrontTail = tail([-0.65, 0.7, 0.2], [-1.4, 0.4, 0.15], [-1.95, -0.1, 0.05], [-2.1, -1, 0.05]);

const pose = (blue, yellow) => ({ blue: [blueStart, ...blue], yellow: [yellowStart, ...yellow] });

const started = pose(blueRestingTail, yellowRestingTail);
const looped = pose(
  [
    [[0.6, 0.75, 0], [0.5, 1.4, 0], [0.45, 2, 0], [0.55, 2.45, 0], [0.8, 2.62, 0], [1.08, 2.45, 0], [1.2, 2, 0], [1.25, 1.2, 0], [1.4, 0.5, 0.1]],
    tail([1.7, -0.2, 0.05], [1.9, -1, 0.05]),
  ],
  yellowRestingTail,
);
const loopLeaning = [[...blueOpenLoop[0], ...blueOpenLoop[1], ...blueOpenLoop[2], blueTail[0]], blueTail.slice(1)];

const yellowSwingingUp = [yellowRiser, [[0, 3, -0.2], [0.1, 6, -0.2], [0.1, 20, -0.2]]];
const yellowSwingingOut = [[[-0.65, 0.7, 0], [-0.9, 1.2, -0.1], [-1.4, 1.6, -0.2]], [[-2.4, 2.2, -0.2], [-4, 3, -0.2], [-18, 8, -0.2]]];
const yellowSwingingRight = [yellowRiser, [[0.45, 2.02, -0.2], [1.1, 2.5, -0.2], [2.2, 3.1, -0.22], [3.6, 3.4, -0.25], [19, 5, -0.25]]];
const yellowBehindRight = [yellowRiser, [[0.45, 2.03, -0.2], [1, 2.32, -0.2], [1.8, 2.8, -0.2], [3.5, 4, -0.2], [17, 13, -0.2]]];
const behind = pose(loopLeaning, yellowBehindRight);

const yellowRoundRight = [yellowRiser, tail([0.45, 2.02, -0.19], [1, 2.3, -0.12], [1.7, 2.4, 0.2], [2.6, 2, 0.75], [2.95, 0.9, 1], [3, -1, 1])];
const yellowTowardViewer = [yellowRiser, tail([0.45, 1.98, -0.17], [0.95, 2.1, 0.1], [1.3, 1.95, 0.7], [1.1, 1.3, 1.1], [0.6, 0.2, 1.1], [0.3, -1, 0.9])];
const wrappedYellow = [yellowRiser, [...yellowWrap.slice(4), [0, 1.1, 0.2], ...yellowFrontTail]];

const flatAcrossHole = [yellowWrap, [[0.3, 1.27, 0.21], [0.15, 1.18, 0.2]], [[0, 1.08, 0.2], [-0.3, 0.9, 0.2]], yellowFrontTail];
const pushedIntoHole = [
  yellowWrap,
  [[0.3, 1.2, 0.2], [0.2, 1.02, 0.02], [0.28, 0.92, -0.2], [0.4, 0.82, -0.26]],
  [[0.28, 0.7, -0.2], [0.12, 0.7, 0.03], [-0.12, 0.72, 0.2]],
  yellowFrontTail,
];
const rightLoop = [
  yellowWrap,
  [[0.3, 1.2, 0.2], [0.22, 1.02, 0.03], [0.42, 0.95, -0.18], [0.75, 0.97, -0.2], [1.2, 1, -0.2], [1.75, 0.98, -0.2], [2, 0.82, -0.2]],
  [[1.75, 0.66, -0.2], [1.2, 0.68, -0.2], [0.75, 0.7, -0.2], [0.4, 0.7, -0.16], [0.14, 0.7, 0.04], [-0.12, 0.72, 0.2]],
  yellowFrontTail,
];

const foldedOverTop = [
  blueBase,
  [[-0.12, 1.88, 0.02], [-0.5, 2.05, -0.05], [-1.1, 1.95, -0.25], [-1.6, 1.6, -0.35]],
  [[-1.68, 1.98, -0.32], [-0.95, 2.4, -0.15], [0.1, 2.2, 0]],
  blueTail,
];
const legIntoHole = [[-0.12, 1.88, 0.02], [-0.42, 1.92, -0.15], [-0.62, 1.6, -0.36], [-0.45, 1.3, -0.36]];
const legOutOfHole = [[-0.62, 1.1, -0.4], [-0.95, 1.6, -0.4], [-0.6, 2.15, -0.15], [0.2, 2.1, 0]];
const loopThroughHole = (toApex, fromApex) => [blueBase, legIntoHole, toApex, fromApex, legOutOfHole, blueTail];

const fedIntoHoleWhole = [
  blueBase,
  [...legIntoHole, [-0.3, 1.2, -0.24], [-0.22, 1.08, -0.16]],
  [[-0.26, 0.96, -0.24], ...legOutOfHole],
  blueTail,
];
const fedIntoHole = loopThroughHole([[-0.3, 1.2, -0.24], [-0.22, 1.08, -0.16]], [[-0.26, 0.96, -0.24]]);
const risingInHole = loopThroughHole([[-0.25, 1.2, -0.1], [-0.15, 1.07, 0.2]], [[-0.2, 0.94, -0.1], [-0.36, 0.99, -0.3]]);
const overRiser = loopThroughHole(
  [[-0.22, 1.2, -0.05], [-0.4, 1.14, 0.22], [-0.8, 1.04, 0.32]],
  [[-0.4, 0.92, 0.22], [-0.2, 0.95, -0.05], [-0.36, 1, -0.3]],
);
const leftLoop = loopThroughHole(
  [[-0.25, 1.2, -0.05], [-0.42, 1.14, 0.2], [-0.8, 1.12, 0.25], [-1.4, 1.18, 0.2], [-1.85, 1.14, 0.2], [-2, 0.98, 0.2]],
  [[-1.85, 0.82, 0.2], [-1.4, 0.82, 0.2], [-0.8, 0.9, 0.24], [-0.42, 0.92, 0.2], [-0.2, 0.96, -0.05], [-0.36, 1.02, -0.3]],
);

export const firstPose = started;

export const morphs = [
  [started, looped],
  [looped, pose(loopLeaning, yellowSwingingOut), pose(loopLeaning, yellowSwingingUp), pose(loopLeaning, yellowSwingingRight), behind],
  [behind, pose(loopLeaning, yellowRoundRight), pose(loopLeaning, yellowTowardViewer), pose(loopLeaning, wrappedYellow)],
  [pose(blueOpenLoop, flatAcrossHole), pose(blueOpenLoop, pushedIntoHole)],
  [pose(blueOpenLoop, pushedIntoHole), pose(blueOpenLoop, rightLoop)],
  [pose(blueOpenLoop, rightLoop), pose(foldedOverTop, rightLoop), pose(fedIntoHoleWhole, rightLoop)],
  [pose(fedIntoHole, rightLoop), pose(risingInHole, rightLoop), pose(overRiser, rightLoop), pose(leftLoop, rightLoop)],
];

export const knots = {
  standard: { morphCount: 5, loopSofteningPasses: 60 },
  berluti: { morphCount: 7, loopSofteningPasses: 0 },
};
