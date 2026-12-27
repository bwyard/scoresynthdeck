import { ITEMS } from '../converter';

/**
 * The drawing, page by page: where each part is, in steps of 1.27 mm from the top left. Signals go from left to right.
 * `route.ts` draws the wires.
 */
export type Placed = Readonly<{
  name: string;
  unit: number;
  x: number;
  y: number;
  turn: 0 | 90 | 180 | 270;
}>;
export type Page = Readonly<{
  title: string;
  placed: readonly Placed[];
  /** These get their name at each contact. All others are joined by a wire. */
  named: readonly string[];
  /** Supplies that are drawn as a wire here, and not with a sign at each contact. */
  wired?: readonly string[];
  /** Supplies that come out of something passive. KiCad has to be told that they are there. */
  fed?: readonly string[];
  /** A3 when it does not fit on A4. */
  paper?: 'A3';
  notes: readonly (readonly [x: number, y: number, words: string])[];
}>;
type At = readonly [x: number, y: number];

const netAt = (name: string, end: 0 | 1) => {
  const item = ITEMS.find((other) => other.name === name);
  if (item === undefined) throw new Error(`There is no ${name}`);
  return item.nets[item.part.pins[end] ?? ''];
};
const chip = (name: string, [x, y]: At, unit = 0): Placed => ({ name, unit, x, y, turn: 0 });
/** Lying, with this net on the left. */
const flat = (name: string, [x, y]: At, left: string): Placed => ({
  ...{ name, unit: 0, x, y, turn: netAt(name, 0) === left ? 0 : 180 },
});
/** Standing, with this net at the bottom. */
const upright = (name: string, [x, y]: At, bottom = 'GND'): Placed => ({
  ...{ name, unit: 0, x, y, turn: netAt(name, 1) === bottom ? 270 : 90 },
});
const row = (names: readonly string[], [x, y]: At, pitch = 11) =>
  names.map((name, i) => upright(name, [x + i * pitch, y]));

/** The resistors in the lines of J1, each at the height of its contact. */
const LINES = [
  [1, 'BCK', 21],
  [2, 'LRCK', 29],
  [3, 'DATA_MAIN', 37],
  [4, 'DATA_HEAD', 41],
  [5, 'DATA_AMP', 49],
] as const;
const pi: Page = {
  title: 'From and to the Pi',
  placed: [
    chip('J1', [22, 40]),
    ...LINES.map(([nr, net, y]) => flat(`R10${String(nr)}`, [nr === 4 ? 64 : 52, y], `PI_${net}`)),
    chip('U13', [104, 38]),
    upright('R1302', [140, 46]),
    upright('R1301', [152, 46]),
    upright('C1301', [178, 38]),
    chip('J2', [22, 98]),
    upright('R114', [60, 118]),
    chip('X1', [116, 92]),
    upright('C110', [94, 102]),
    flat('R110', [140, 91], 'MCLK_SPARE'),
    upright('R1303', [156, 100]),
  ],
  named: ['DATA_IN_1', 'DATA_IN_2', 'PI_MUTE_N', 'PI_MAIN_ON', 'PI_AMP_ON', 'PI_ARMED'],
  notes: [
    [12, 12, 'The Pi makes both clocks. U13 lets go of all lines when this board has no power.'],
    [90, 82, 'Not placed: an oscillator, in case the clock of the Pi is not good enough.'],
  ],
};
const silence: Page = {
  title: 'Silence until it is meant',
  placed: [
    chip('U16', [40, 24]),
    upright('R1601', [66, 20], 'POWER_OK'),
    upright('C1601', [20, 34]),
    upright('R111', [40, 62]),
    chip('U15', [98, 50]),
    upright('C1501', [120, 66]),
    chip('U14', [160, 24], 3),
    upright('R1402', [180, 32]),
    chip('U14', [160, 55], 0),
    upright('R1401', [180, 63]),
    upright('R112', [40, 92]),
    chip('U14', [160, 85], 1),
    upright('R113', [40, 122]),
    chip('U14', [160, 115], 2),
    flat('R115', [190, 98], 'ARMED'),
    chip('U14', [60, 140], 4),
    upright('C1401', [80, 140]),
  ],
  named: [],
  notes: [
    [
      ...([12, 12] as const),
      'POWER_OK is low while the 5 V are cut off (U10), and until 0.2 s after 3.3 V are there (U16).',
    ],
    [84, 40, 'ARMED: set when the Pi raises mute, cleared by every power fault.'],
  ],
};
const guarded: Page = {
  title: '5 V, and three times 3.3 V',
  placed: [
    chip('J3', [18, 30]),
    upright('D50', [38, 38]),
    upright('C1001', [56, 38]),
    upright('R1001', [72, 34], 'GUARD_LOW'),
    upright('R1002', [72, 46], 'GUARD_HIGH'),
    upright('R1003', [72, 58]),
    chip('U10', [98, 39]),
    upright('C1002', [122, 58]),
    upright('R1004', [134, 58]),
    flat('FB1', [140, 31], 'V5_GATED'),
    upright('C1003', [156, 38]),
    upright('C1004', [178, 38]),
    ...([7, 8, 9] as const).flatMap((n, i) => [
      upright(`C${String(n)}01`, [18 + i * 68, 100]),
      chip(`U${String(n)}`, [38 + i * 68, 93]),
      upright(`C${String(n)}02`, [58 + i * 68, 100]),
    ]),
  ],
  named: ['POWER_OK'],
  wired: ['V5_PLUG', 'V5', 'V3A', 'V3P', 'V3D'],
  fed: ['V5_PLUG', 'V5', 'GND'],
  notes: [
    [
      ...([12, 12] as const),
      'U10 lets the 5 V in slowly, and cuts them off below 4.4 V, above 5.4 V, and above 0.93 to 1.06 A.',
    ],
    [12, 78, 'Analog, charge pumps and logic each have their own 3.3 V.'],
  ],
};
const switched: Page = {
  title: 'Plus and minus 7.5 V, switched',
  placed: [
    flat('FB2', [20, 24], 'V5'),
    upright('C1101', [32, 32]),
    upright('C1102', [44, 32]),
    flat('R1101', [58, 30], 'V5_SWITCHER'),
    upright('C1103', [68, 40]),
    chip('U11', [96, 46]),
    upright('C1106', [72, 78]),
    upright('C1108', [60, 78]),
    upright('C1109', [48, 78]),
    flat('L1', [128, 16], 'V5_SWITCHER'),
    flat('D60', [148, 24], 'BOOST_COIL'),
    upright('C1104', [196, 34]),
    upright('C1105', [208, 34]),
    upright('R1103', [164, 32], 'RAW_PLUS_FB'),
    upright('C1107', [178, 32], 'RAW_PLUS_FB'),
    upright('R1102', [164, 46]),
    upright('R1104', [146, 62], 'RAW_MINUS_FB'),
    upright('R1105', [146, 78], 'RAW_MINUS'),
    upright('C1110', [160, 78], 'RAW_MINUS'),
    upright('L2', [130, 104]),
    flat('D61', [150, 94], 'INVERT_COIL'),
    upright('C1111', [180, 102]),
    upright('C1112', [194, 102]),
  ],
  named: ['SUPPLY_ON'],
  wired: ['V5_SWITCHER', 'V5_QUIET', 'RAW_PLUS', 'RAW_MINUS'],
  fed: ['V5_SWITCHER', 'V5_QUIET', 'RAW_PLUS', 'RAW_MINUS'],
  notes: [
    [12, 12, 'Switches 1.4 million times in a second, all the time. The next page takes that out.'],
  ],
};
const clean: Page = {
  title: 'Plus and minus 6 V, clean',
  placed: [
    upright('C1201', [40, 40]),
    upright('C1203', [40, 66]),
    upright('C1202', [58, 54]),
    chip('U12', [86, 46]),
    upright('R1202', [118, 40], 'VPLUS_FB'),
    upright('C1206', [132, 40], 'VPLUS_FB'),
    upright('R1201', [118, 54]),
    upright('R1203', [118, 70], 'VMINUS_FB'),
    upright('R1204', [118, 86], 'VMINUS'),
    upright('C1207', [132, 86], 'VMINUS'),
    upright('C1204', [152, 40]),
    upright('D51', [170, 40]),
    upright('C1205', [152, 100]),
    upright('D52', [170, 100]),
  ],
  named: [],
  wired: ['RAW_PLUS', 'RAW_MINUS', 'VPLUS', 'VMINUS'],
  notes: [[12, 12, 'D51 and D52 take what a mixer with 48 V sends back into the outputs.']],
};

const dac = (n: 1 | 2 | 3, y: number): readonly Placed[] => {
  const nr = String(n);
  const c = (i: number) => `C${nr}0${String(i)}`;
  return [
    chip(`U${nr}`, [40, y]),
    upright(c(6), [70, y - 2], `DAC_${nr}_FLY_N`),
    ...row([c(1), c(7)], [84, y + 10]),
    ...row([c(2), c(3), c(4), c(5), c(8), c(9)], [108, y + 10]),
  ];
};
const TO_C = ['HEAD_L_P', 'HEAD_L_N', 'HEAD_R_P', 'HEAD_R_N', 'MAIN_L_P', 'MAIN_R_P'] as const;
/** The heights of their contacts in J8. */
const TO_C_ROWS = [78, 82, 90, 94, 102, 106];
const out: Page = {
  title: 'Converters out',
  paper: 'A3',
  placed: [
    ...[dac(1, 40), dac(2, 96), dac(3, 152)].flat(),
    ...TO_C.map((net, i) =>
      flat(`R20${String(i + 1)}`, [i % 2 === 0 ? 212 : 226, TO_C_ROWS[i] ?? 0], net),
    ),
    chip('J8', [270, 97]),
  ],
  named: [
    ...['BCK', 'LRCK', 'MCLK', 'SDA', 'SCL', 'MUTE_N', 'DATA_MAIN', 'DATA_HEAD', 'DATA_AMP'],
    ...['MAIN_L_P', 'MAIN_L_N', 'MAIN_R_P', 'MAIN_R_N', 'AMP_L_N', 'AMP_R_N', 'BUILT_IN'],
    ...['HEAD_L_P', 'HEAD_L_N', 'HEAD_R_P', 'HEAD_R_N'],
  ],
  notes: [
    [
      ...([12, 12] as const),
      'The same chip three times, each with its own address: main 0x4d, headphones 0x4c, Amp 0x4e.',
    ],
  ],
};

/** An input from another board: capacitor, resistor, and one that holds it at 0 V. */
const boardIn = (nr: number, net: string, y: number) => [
  upright(`R4${String(nr)}`, [44, y + 6]),
  flat(`R4${String(nr + 10)}`, [58, y], net),
  flat(`C4${String(nr)}`, [78, y], `${net}_IN`),
];
type Tap = readonly [line: string, node: string];
const lineTap = (nr: number, [line, node]: Tap, y: number) => [
  flat(`R4${String(nr)}`, [58, y], line),
  flat(`C4${String(nr)}`, [78, y], node),
];
const input: Page = {
  title: 'Converter in',
  placed: [
    chip('J4', [22, 36]),
    ...boardIn(12, 'MIC_P', 22),
    ...boardIn(10, 'MIC_N', 36),
    ...boardIn(13, 'INSTRUMENT', 50),
    ...boardIn(11, 'BUILT_IN', 66),
    chip('J9', [20, 108]),
    ...lineTap(14, ['LINE_L', 'NORMAL_L'], 80),
    ...lineTap(16, ['LINE_L', 'LOUD_L'], 90),
    upright('R418', [68, 98]),
    ...lineTap(15, ['LINE_R', 'NORMAL_R'], 112),
    ...lineTap(17, ['LINE_R', 'LOUD_R'], 122),
    upright('R419', [68, 130]),
    upright('C418', [36, 116]),
    upright('C419', [46, 124]),
    chip('U4', [118, 72]),
    flat('R401', [156, 50], 'ADC_DATA_1'),
    flat('R402', [172, 54], 'ADC_DATA_2'),
    ...row(['C401'], [160, 88]),
    ...row(['C403', 'C407'], [174, 92]),
    ...row(['C402', 'C406', 'C404', 'C405', 'C408'], [156, 116]),
  ],
  named: ['BCK', 'LRCK', 'MCLK', 'SDA', 'SCL', 'BUILT_IN', 'SPARE_1', 'SPARE_2'],
  notes: [
    [
      ...([12, 12] as const),
      'Line in reaches two contacts for each side: "normal" directly, "loud" through a divider. The program picks.',
    ],
  ],
};

type Leg = Readonly<{ amp: number; quad: string; nr: number; from: string; to: string }>;
/** One output from left to right: filter with amplifier, 50 ohm, two diodes, relay, 200 ohm. */
const leg = (
  { amp, quad, nr, from, to }: Leg,
  [socket, half]: readonly [number, 0 | 1],
  y: number,
) => {
  const s = String(socket);
  const line = y - 2;
  const part = (letter: string, i: number) => `${letter}${String(nr + i)}`;
  return [
    flat(part('R', 1), [26, line], from),
    upright(part('C', 1), [33, line + 6]),
    flat(part('R', 2), [41, line], `${to}_MID`),
    flat(part('R', 3), [56, line - 7], `${to}_SUM`),
    flat(part('C', 2), [56, line - 14], `${to}_SUM`),
    chip(quad, [56, y], amp),
    flat(part('R', 4), [72, y], `${to}_AMP`),
    chip(`D${s}${String(half + 1)}`, [90, y + 9]),
    chip(`K${s}`, [104, y + 2], half),
    flat(`R${s}8${String(half + 1)}`, [118, y + 2], `${to}_RELAY`),
  ];
};
const driver = (n: 1 | 2, line: string, [x, y]: At) => [
  flat(`R7${String(n)}1`, [x - 16, y], `${line}_ON`),
  upright(`R7${String(n)}2`, [x - 24, y + 6]),
  chip(`Q${String(n)}`, [x, y]),
];
const coil = (n: number, line: string, [x, y]: At) => [
  chip(`K${String(n)}`, [x, y], 2),
  upright(`D${String(n)}3`, [x + 18, y], `${line}_COIL`),
];
const main: Page = {
  title: 'Main out, two XLR',
  placed: [
    ...leg({ amp: 0, quad: 'U5', nr: 510, from: 'MAIN_L_N', to: 'XLR_L_HOT' }, [1, 0], 31),
    ...leg({ amp: 1, quad: 'U5', nr: 520, from: 'MAIN_L_P', to: 'XLR_L_COLD' }, [1, 1], 63),
    ...leg({ amp: 3, quad: 'U5', nr: 530, from: 'MAIN_R_N', to: 'XLR_R_HOT' }, [2, 0], 95),
    ...leg({ amp: 2, quad: 'U5', nr: 540, from: 'MAIN_R_P', to: 'XLR_R_COLD' }, [2, 1], 127),
    chip('J5', [150, 46]),
    chip('J6', [150, 112]),
    ...coil(1, 'MAIN', [158, 28]),
    ...coil(2, 'MAIN', [190, 28]),
    ...driver(1, 'MAIN', [198, 50]),
    chip('U5', [180, 84], 4),
    upright('C501', [196, 84]),
    upright('C502', [210, 84]),
  ],
  named: [],
  notes: [[12, 12, 'Four times the same. At rest each relay joins its socket to ground.']],
};
const amp: Page = {
  title: 'Amp out',
  placed: [
    ...leg({ amp: 0, quad: 'U6', nr: 610, from: 'AMP_L_N', to: 'AMP_TIP' }, [3, 0], 31),
    ...leg({ amp: 1, quad: 'U6', nr: 620, from: 'AMP_R_N', to: 'AMP_RING' }, [3, 1], 63),
    chip('J7', [150, 46]),
    ...coil(3, 'AMP', [186, 28]),
    ...driver(2, 'AMP', [190, 50]),
    chip('U6', [180, 84], 4),
    upright('C601', [196, 84]),
    upright('C602', [210, 84]),
    chip('U6', [56, 104], 2),
    chip('U6', [96, 104], 3),
  ],
  named: [],
  notes: [
    [12, 12, 'The same as the main outputs, with left on the tip and right on the ring.'],
    [40, 92, 'Two amplifiers are left over. They follow the ground, so that they stay still.'],
  ],
};
const PROBES = ITEMS.filter(({ name }) => name.startsWith('TP'));
const tests: Page = {
  title: 'Test points',
  placed: PROBES.map(({ name }, i) =>
    chip(name, [44 + Math.floor(i / 12) * 64, 30 + (i % 12) * 8]),
  ),
  named: PROBES.map(({ nets }) => nets.TEST ?? ''),
  notes: [[12, 12, 'Bare copper for a probe.']],
};

export const PAGES: readonly Page[] = [
  ...[pi, silence, guarded, switched, clean],
  ...[out, input, main, amp, tests],
];
