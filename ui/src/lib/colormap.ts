const STOPS: [number, [number, number, number]][] = [
  [0.0, [68, 1, 84]],
  [0.13, [72, 40, 120]],
  [0.25, [62, 74, 137]],
  [0.38, [49, 104, 142]],
  [0.5, [38, 130, 142]],
  [0.63, [31, 158, 137]],
  [0.75, [53, 183, 121]],
  [0.88, [109, 205, 89]],
  [1.0, [253, 231, 37]]
];

export function colormap(t: number): [number, number, number] {
  const x = Math.min(1, Math.max(0, t));
  for (let i = 1; i < STOPS.length; i++) {
    if (x <= STOPS[i][0]) {
      const [t0, c0] = STOPS[i - 1];
      const [t1, c1] = STOPS[i];
      const f = (x - t0) / (t1 - t0);
      return [
        Math.round(c0[0] + (c1[0] - c0[0]) * f),
        Math.round(c0[1] + (c1[1] - c0[1]) * f),
        Math.round(c0[2] + (c1[2] - c0[2]) * f)
      ];
    }
  }
  return STOPS[STOPS.length - 1][1];
}

export function dbToColor(db: number, lo = -70, hi = 0): [number, number, number] {
  const t = (db - lo) / (hi - lo);
  return colormap(t);
}
