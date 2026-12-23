const sharedSteps = [
  { caption: "파랑과 노랑을 엇걸어 한 번 묶어요" },
  { caption: "파랑 끈으로 고리를 만들어요" },
  { caption: "노랑 끈을 고리 뒤로 넘겨요" },
  { caption: "노랑 끈을 고리 앞으로 감아요" },
  { caption: "노랑 끈을 가운데 구멍에 넣어요" },
  { caption: "노랑을 뒤로 빼 오른쪽 고리 완성" },
];
const tighteningStep = { caption: "파랑·노랑 고리를 당겨 조여요" };

export const defaultKnot = "standard";

export const knots = {
  standard: {
    name: "기본 나비매듭",
    steps: [...sharedSteps, tighteningStep],
  },
  berluti: {
    name: "벌루티 매듭",
    steps: [
      ...sharedSteps,
      { caption: "파랑 고리를 감아 구멍 뒤로 넣어요", isKey: true },
      { caption: "파랑 고리를 앞으로 빼 왼쪽으로", isKey: true },
      tighteningStep,
    ],
  },
  "four-in-hand": {
    name: "넥타이",
    steps: [
      { caption: "거울 보듯 서서 파랑을 더 길게" },
      { caption: "파랑을 노랑 앞으로 넘겨요" },
      { caption: "파랑을 노랑 뒤로 돌려요" },
      { caption: "파랑을 앞으로 한 번 더 감아요" },
      { caption: "파랑을 목 고리 뒤에서 위로", isKey: true },
      { caption: "파랑을 앞 고리 속으로 내려요", isKey: true },
      { caption: "노랑을 잡고 매듭을 올려요" },
    ],
  },
};
