import { C, type Item, J, move, type Place, R, twoEnded } from './item';
import { FILTER, LINE_IN, OUT, RAIL } from './limits';
import {
  BAT54S,
  G6K,
  LM27762,
  MMBT3904,
  OPA1679,
  OSCILLATOR,
  PCM1865,
  PCM5242,
  TPS7A2033,
} from './parts';
import { DIODE, FUSE, largeResistor, SURGE_DIODE, TEST_POINT } from './small-parts';

/**
 * The converter board: what is on it, what is connected to what, and where it is. Why it is like this is in
 * docs/audio-board.md, and the values of the inputs and outputs are in `limits.ts`.
 */
export const SIZE = { width: 100, height: 56.5 } as const;
export const LAYERS = 4;
/** For M2.5, without metal around them: the board may touch the case in one place only, and that is a wire. */
export const HOLES = { diameter: 2.7, x: 46.5, y: 24.75 } as const;

/** Keeps the edges of the clocks from ringing on the cable. The usual value, to be looked at on the first board. */
const LINE_OHM = 33;
/** Holds a line down while nobody drives it. Far below the pull-up of the Pi, which is about 50 000. */
const PULL_DOWN = 10_000;
/** Between a converter and a wire that leaves the board. */
const TO_BOARD_C = 100;
/** In front of the inputs of the other boards. Small next to the 10 000 of the converter, it only limits a fault. */
const FROM_BOARD = 1_000;
/** Keeps an input at 0 V while its plug is empty. */
const EMPTY = 100_000;
/** 2.6 mA into the transistor, for the 42 mA of two relays. */
const BASE = 1_000;
/** The driver of the Pi looks at this one. See "The driver" in the doc. */
const STRAP = 1_000;

type Dac = Readonly<{
  nr: 1 | 2 | 3;
  data: string;
  /** Address: 0x4c, and ADR1 adds 1 and ADR2 adds 2. */
  adr1: 'V3D' | 'GND';
  adr2: 'V3D' | 'GND';
  /** Left +, left -, right -, right +. */
  out: readonly (string | null)[];
  at: Place;
}>;
/** The capacitors are those of TI's figure 80. */
const dac = ({ nr, data, adr1, adr2, out, at }: Dac): readonly Item[] => {
  const n = String(nr);
  const [OUTLP = null, OUTLN = null, OUTRN = null, OUTRP = null] = out;
  return move(at, [
    {
      name: `U${n}`,
      part: PCM5242,
      nets: {
        ...{ OUTLP, OUTLN, OUTRN, OUTRP, ADR1: adr1, ADR2: adr2 },
        ...{ BCK: 'BCK', LRCK: 'LRCK', DIN: data, SCK: 'MCLK' },
        ...{ SDA: 'SDA', SCL: 'SCL', XSMT: 'MUTE_N' },
        ...{ AVDD: 'V3A', CPVDD: 'V3P', DVDD: 'V3D', AGND: 'GND', CPGND: 'GND', DGND: 'GND' },
        ...{ LDOO: `D${n}_LDO`, CAPP: `D${n}_CP`, CAPM: `D${n}_CM`, VNEG: `D${n}_NEG` },
        // I2C, and the outputs around 0 V.
        ...{ MODE1: 'GND', MODE2: 'V3D', VCOM: 'GND', PLATE: 'GND' },
        ...{ GPIO3: null, GPIO4: null, GPIO5: null, GPIO6: null, NC29: null, NC30: null },
      },
      at: [0, 0],
    },
    C(`C${n}01`, '1uF', ['GND', `D${n}_LDO`], [-4.7, 2.85]),
    C(`C${n}02`, '100nF', ['GND', 'V3D'], [-4.7, 1.35]),
    C(`C${n}03`, '10uF', ['GND', 'V3D'], [-7.95, 1.9]),
    C(`C${n}04`, '100nF', ['GND', 'V3P'], [-4.7, -0.15]),
    C(`C${n}05`, '2.2uF', ['GND', 'V3P'], [-7.73, -0.2]),
    C(`C${n}06`, '2.2uF', [`D${n}_CM`, `D${n}_CP`], [-3.95, -2.4, 90]),
    C(`C${n}07`, '2.2uF', ['GND', `D${n}_NEG`], [-2.4, -4.66, 90]),
    C(`C${n}08`, '100nF', ['GND', 'V3A'], [1.1, -4.66, 90]),
    C(`C${n}09`, '10uF', ['GND', 'V3A'], [2.9, -4.88, 90]),
  ]);
};
const dacs: readonly Item[] = [
  ...dac({
    ...{ nr: 1, data: 'DATA_MAIN', adr1: 'V3D', adr2: 'GND', at: [-2, -2, 90] },
    out: ['MAIN_LP', 'MAIN_LN', 'MAIN_RN', 'MAIN_RP'],
  }),
  ...dac({
    ...{ nr: 2, data: 'DATA_HEAD', adr1: 'GND', adr2: 'GND', at: [-19, -2, 90] },
    out: ['HEAD_LP', 'HEAD_LN', 'HEAD_RN', 'HEAD_RP'],
  }),
  ...dac({
    ...{ nr: 3, data: 'DATA_AMP', adr1: 'GND', adr2: 'V3D', at: [-2, -15.8, 90] },
    out: [null, 'AMP_LN', 'AMP_RN', null],
  }),
];

/** One of the two contacts that Line in uses for each side. */
const lineTap = (n: string, ends: readonly [string, string, string], x: number) => {
  const [line, node, pin] = ends;
  return [
    R(`R4${n}`, LINE_IN.loud.series, [node, line], [x, 9.35, 90]),
    C(`C4${n}`, '10uF', [pin, node], [x, 6.1, 90]),
  ];
};
/** An input that comes from another board. */
const boardIn = (n: string, ends: readonly [string, string], x: number) => {
  const [name, pin] = ends;
  return [
    R(`R4${n}`, EMPTY, [name, 'GND'], [x, 12.4, 90]),
    R(`R4${String(Number(n) + 10)}`, FROM_BOARD, [`${name}_IN`, name], [x, 9.35, 90]),
    C(`C4${n}`, '10uF', [pin, `${name}_IN`], [x, 6.1, 90]),
  ];
};
/** The PCM1865. Its address is 0x4a. The program picks the contacts. */
const adc: readonly Item[] = move(
  [1, 8],
  [
    {
      name: 'U4',
      part: PCM1865,
      nets: {
        ...{ VINL1_VIN1P: 'A_MIC_P', VINL2_VIN1M: 'A_MIC_N' },
        ...{ VINR1_VIN2P: 'A_INSTRUMENT', VINR2_VIN2M: 'A_BUILT_IN' },
        ...{ VINL3_VIN4P: 'A_LOUD_L', VINR3_VIN3P: 'A_LOUD_R' },
        ...{ VINL4_VIN4M: 'A_NORMAL_L', VINR4_VIN3M: 'A_NORMAL_R' },
        ...{ BCK: 'BCK', LRCK: 'LRCK', SCKI: 'MCLK', DOUT: 'A_DATA_1', GPIO0: 'A_DATA_2' },
        ...{ GPIO1: 'SPARE_1', GPIO2: 'SPARE_2', GPIO3: null },
        ...{ SDA: 'SDA', SCL: 'SCL', AD: 'GND', MD0: 'GND' },
        ...{ AVDD: 'V3A', DVDD: 'V3D', IOVDD: 'V3D', AGND: 'GND', DGND: 'GND' },
        ...{ VREF: 'A_REF', LDO: 'A_LDO', MICBIAS: null, XI: 'GND', XO: null },
      },
      at: [0, 0],
    },
    C('C401', '1uF', ['GND', 'A_REF'], [-5.4, 1.9]),
    C('C402', '100nF', ['GND', 'V3A'], [-5.4, 0.4]),
    C('C403', '100nF', ['GND', 'A_LDO'], [-5.4, -1.1]),
    C('C404', '100nF', ['GND', 'V3D'], [-5.4, -2.6]),
    C('C405', '100nF', ['GND', 'V3D'], [-5.4, -4.1]),
    C('C406', '10uF', ['GND', 'V3A'], [-8.7, 1.1]),
    C('C407', '10uF', ['GND', 'A_LDO'], [-8.7, -1]),
    C('C408', '10uF', ['GND', 'V3D'], [-8.7, -3.1]),
    R('R401', LINE_OHM, ['A_DATA_1', 'DATA_IN_1'], [5.4, -2.6]),
    R('R402', LINE_OHM, ['A_DATA_2', 'DATA_IN_2'], [5.4, -0.6]),
    ...boardIn('10', ['MIC_N', 'A_MIC_N'], -6.6),
    ...boardIn('11', ['BUILT_IN', 'A_BUILT_IN'], -4.6),
    ...boardIn('12', ['MIC_P', 'A_MIC_P'], -2.6),
    ...boardIn('13', ['INSTRUMENT', 'A_INSTRUMENT'], -0.6),
    ...lineTap('14', ['LINE_L', 'NORMAL_L', 'A_NORMAL_L'], 1.4),
    ...lineTap('15', ['LINE_R', 'NORMAL_R', 'A_NORMAL_R'], 3.4),
    ...lineTap('16', ['LINE_L', 'LOUD_L', 'A_LOUD_L'], 5.4),
    ...lineTap('17', ['LINE_R', 'LOUD_R', 'A_LOUD_R'], 7.4),
    R('R418', LINE_IN.loud.shunt, ['LOUD_L', 'GND'], [9.3, 9.35, 90]),
    R('R419', LINE_IN.loud.shunt, ['LOUD_R', 'GND'], [11, 9.35, 90]),
    C('C418', '470pF', ['GND', 'LINE_L'], [5.4, 12.4, 90]),
    C('C419', '470pF', ['GND', 'LINE_R'], [7.4, 12.4, 90]),
  ],
);

type Leg = Readonly<{
  /** Its parts are numbered from here. */
  nr: number;
  from: string;
  to: string;
  amp: 'A' | 'B' | 'C' | 'D';
}>;
/** An amplifier that turns the signal over, so the minus of the converter becomes the plus of the socket. */
const leg = ({ nr, from, to, amp }: Leg): readonly Item[] => {
  const [minus, middle, out] = [`${to}_SUM`, `${to}_MID`, `${to}_AMP`];
  const x = amp === 'A' || amp === 'B' ? -1 : 1;
  const y = amp === 'A' || amp === 'D' ? 1 : -1;
  const at = (column: 0 | 1, row: 0 | 1 | 2): Place => [
    x * ([5.5, 8.55] as const)[column],
    y * ([0.8, 2.35, 3.9] as const)[row],
    x === 1 ? 180 : 0,
  ];
  const n = (i: number) => String(nr + i);
  return [
    R(`R${n(1)}`, FILTER.series, [from, middle], at(1, 0)),
    C(`C${n(1)}`, FILTER.middle, ['GND', middle], at(1, 1)),
    R(`R${n(2)}`, FILTER.series, [middle, minus], at(0, 0)),
    R(`R${n(3)}`, FILTER.feedback, [out, minus], at(0, 1)),
    C(`C${n(2)}`, FILTER.across, [out, minus], at(0, 2)),
    R(`R${n(4)}`, OUT.inner, [`${to}_SAFE`, out], at(1, 2)),
  ];
};
/** Without its own signal an amplifier follows the ground, so that it stays still. */
const idle = (name: string, amp: string) => ({
  [`IN${amp}_P`]: 'GND',
  [`IN${amp}_N`]: `${name}_IDLE_${amp}`,
  [`OUT${amp}`]: `${name}_IDLE_${amp}`,
});
const quad = (name: string, nr: number, legs: readonly Leg[]): readonly Item[] => {
  const used = legs.map(({ amp, to }) => ({
    [`IN${amp}_P`]: 'GND',
    [`IN${amp}_N`]: `${to}_SUM`,
    [`OUT${amp}`]: `${to}_AMP`,
  }));
  const free = ['A', 'B', 'C', 'D'].filter((amp) => legs.every((other) => other.amp !== amp));
  return [
    {
      name,
      part: OPA1679,
      nets: Object.fromEntries(
        [
          { VPLUS: 'VPLUS', VMINUS: 'VMINUS' },
          ...used,
          ...free.map((amp) => idle(name, amp)),
        ].flatMap((nets) => Object.entries(nets)),
      ),
      at: [0, 0],
    },
    C(`C${String(nr + 1)}`, '100nF', ['GND', 'VPLUS'], [-1.6, 3.55]),
    C(`C${String(nr + 2)}`, '100nF', ['GND', 'VMINUS'], [1.6, 3.55]),
    ...legs.flatMap(leg),
  ];
};
const amplifiers: readonly Item[] = [
  ...move(
    [15, -1],
    quad('U5', 500, [
      { nr: 510, from: 'MAIN_LN', to: 'XLR_L_HOT', amp: 'A' },
      { nr: 520, from: 'MAIN_LP', to: 'XLR_L_COLD', amp: 'B' },
      { nr: 530, from: 'MAIN_RN', to: 'XLR_R_HOT', amp: 'D' },
      { nr: 540, from: 'MAIN_RP', to: 'XLR_R_COLD', amp: 'C' },
    ]),
  ),
  ...move(
    [15, -15],
    quad('U6', 600, [
      { nr: 610, from: 'AMP_LN', to: 'AMP_TIP', amp: 'A' },
      { nr: 620, from: 'AMP_RN', to: 'AMP_RING', amp: 'B' },
    ]),
  ),
];

/** Diodes to the supplies, a relay that joins the socket to ground at rest, and 200 ohm. */
const socket = (n: 1 | 2 | 3, names: readonly [string, string], y: number): readonly Item[] => {
  const [a, b] = names;
  const coil = n === 3 ? 'AMP_COIL' : 'MAIN_COIL';
  const clamp = (name: string, i: number): Item => ({
    name: `D${String(n)}${String(i)}`,
    part: BAT54S,
    nets: { ANODE: 'VMINUS', CATHODE: 'VPLUS', MIDDLE: `${name}_SAFE` },
    at: [-6.8, 1.75 - (i - 1) * 3.5],
  });
  return move(
    [34, y],
    [
      clamp(a, 1),
      clamp(b, 2),
      {
        name: `K${String(n)}`,
        part: G6K,
        nets: {
          ...{ COIL_PLUS: 'V5', COIL_MINUS: coil, REST_A: 'GND', REST_B: 'GND' },
          ...{ ON_A: `${a}_SAFE`, ARM_A: `${a}_RELAY`, ON_B: `${b}_SAFE`, ARM_B: `${b}_RELAY` },
        },
        at: [0, 0],
      },
      twoEnded(`D${String(n)}3`, DIODE, ['V5', coil], [0, 6.45]),
      ...[a, b].map((name, i) => ({
        ...twoEnded(
          `R${String(n)}8${String(i + 1)}`,
          largeResistor(OUT.outer),
          [`${name}_RELAY`, name],
          [7.5, 1.3 - i * 2.6],
        ),
        value: `${String(OUT.outer)}ohm`,
      })),
    ],
  );
};
/** The coil gets no current until the program says so. */
const driver = (n: 1 | 2, line: string, at: Place): readonly Item[] => {
  const nr = String(n);
  return move(at, [
    {
      name: `Q${nr}`,
      part: MMBT3904,
      nets: { BASE: `${line}_BASE`, EMITTER: 'GND', COLLECTOR: `${line}_COIL` },
      at: [0, 0],
    },
    R(`R7${nr}1`, BASE, [`${line}_ON`, `${line}_BASE`], [-3.6, 0.8]),
    R(`R7${nr}2`, PULL_DOWN, [`${line}_ON`, 'GND'], [-3.6, -0.8]),
  ]);
};
const sockets: readonly Item[] = [
  ...socket(1, ['XLR_L_HOT', 'XLR_L_COLD'], 13.5),
  ...socket(2, ['XLR_R_HOT', 'XLR_R_COLD'], 0.5),
  ...socket(3, ['AMP_TIP', 'AMP_RING'], -13),
  ...driver(1, 'MAIN', [27.2, 19.2]),
  ...driver(2, 'AMP', [27.2, -19.2]),
  twoEnded('D51', SURGE_DIODE, ['VPLUS', 'GND'], [20.5, 7.5]),
  twoEnded('D52', SURGE_DIODE, ['GND', 'VMINUS'], [20.5, 11.5]),
];

/** 3.3 V for one kind of contact. */
const regulator = (n: 7 | 8 | 9, out: string, at: Place): readonly Item[] => {
  const nr = String(n);
  return move(at, [
    {
      name: `U${nr}`,
      part: TPS7A2033,
      nets: { IN: 'V5', EN: 'V5', GND: 'GND', NC: null, OUT: out },
      at: [0, 0],
    },
    C(`C${nr}01`, '1uF', ['GND', 'V5'], [-2.85, 0, 90]),
    C(`C${nr}02`, '1uF', ['GND', out], [2.85, 0, 90]),
  ]);
};
/** The parts sit as in figure 7-5 of the data sheet. */
const plusAndMinus: readonly Item[] = move(
  [-30.5, -18.5],
  [
    {
      name: 'U10',
      part: LM27762,
      nets: {
        ...{ VIN: 'V5', EN_PLUS: 'V5', EN_MINUS: 'V5', GND: 'GND', PLATE: 'GND', PGOOD: 'GND' },
        ...{ C1_PLUS: 'P_C1P', C1_MINUS: 'P_C1M', CP: 'P_CP' },
        ...{ OUT_PLUS: 'VPLUS', FB_PLUS: 'P_FBP', OUT_MINUS: 'VMINUS', FB_MINUS: 'P_FBM' },
      },
      at: [0, 0],
    },
    C('C1001', '10uF', ['GND', 'V5'], [-2.5, 0, 90]),
    C('C1002', '1uF', ['P_C1M', 'P_C1P'], [2.25, 0, 90]),
    C('C1003', '4.7uF', ['GND', 'P_CP'], [-4.6, -0.2, 90]),
    C('C1004', '10uF', ['VPLUS', 'GND'], [2.95, 2.75]),
    C('C1005', '10uF', ['GND', 'VMINUS'], [-2.95, -2.95]),
    R('R1001', RAIL.plus, ['VPLUS', 'P_FBP'], [-2.4, 4.1]),
    R('R1002', RAIL.lower, ['GND', 'P_FBP'], [-2.4, 2.55]),
    R('R1003', RAIL.minus, ['P_FBM', 'VMINUS'], [2.4, -4.1]),
    R('R1004', RAIL.lower, ['P_FBM', 'GND'], [2.4, -2.55]),
  ],
);
const supplies: readonly Item[] = [
  twoEnded('F1', FUSE, ['V5_PLUG', 'V5'], [-40.5, -13.5]),
  twoEnded('D50', SURGE_DIODE, ['V5', 'GND'], [-40, -16.8]),
  C('C1000', '10uF', ['V5', 'GND'], [-40, -20]),
  ...plusAndMinus,
  ...regulator(7, 'V3A', [-13, -16.5]),
  ...regulator(8, 'V3P', [-21, -16.5]),
  ...regulator(9, 'V3D', [-21, -21.5]),
];

/** An oscillator, in case the clock of the Pi is not good enough. The factory leaves all of it empty. */
const oscillator: readonly Item[] = [
  {
    name: 'X1',
    part: OSCILLATOR,
    nets: { ENABLE: 'V3D', VDD: 'V3D', GND: 'GND', OUT: 'MCLK_SPARE' },
    at: [-14.5, 7],
  },
  C('C110', '100nF', ['V3D', 'GND'], [-14.5, 9.6]),
  R('R110', LINE_OHM, ['MCLK_SPARE', 'MCLK'], [-14.5, 4.4]),
];
const spareClock = oscillator.map((item): Item => ({ ...item, isLeftOut: true }));

const inlet = (nr: number, name: string, y: number) =>
  R(`R10${String(nr)}`, LINE_OHM, [`PI_${name}`, name], [-41.8, y]);
const toBoardC = (nr: number, name: string, x: number) =>
  R(`R20${String(nr)}`, TO_BOARD_C, [name, `C_${name}`], [x, 20.5, 90]);
const lines: readonly Item[] = [
  inlet(1, 'BCK', -1.5),
  inlet(2, 'LRCK', 2.5),
  inlet(3, 'DATA_MAIN', 6.5),
  inlet(4, 'DATA_HEAD', 8.5),
  inlet(5, 'DATA_AMP', 12.5),
  R('R106', PULL_DOWN, ['MCLK', 'GND'], [-18.7, 7, 90]),
  R('R107', PULL_DOWN, ['MUTE_N', 'GND'], [-34, 20.5, 90]),
  R('R108', STRAP, ['INPUTS_THERE', 'GND'], [-28, 20.5, 90]),
  toBoardC(1, 'HEAD_LP', -23.2),
  toBoardC(2, 'HEAD_LN', -21.2),
  toBoardC(3, 'HEAD_RP', -17.2),
  toBoardC(4, 'HEAD_RN', -15.2),
  toBoardC(5, 'MAIN_LP', -11.2),
  toBoardC(6, 'MAIN_RP', -9.2),
];

/** Each has another number of contacts, except the two XLR, which carry left and right. */
const plugs: readonly Item[] = [
  // prettier-ignore
  J('J1', [
    'GND', 'PI_BCK', 'GND', 'PI_LRCK', 'GND', 'PI_DATA_MAIN',
    'PI_DATA_HEAD', 'GND', 'PI_DATA_AMP', 'DATA_IN_1', 'DATA_IN_2', 'GND',
  ], [-47, -3.5, 90]),
  J('J2', ['GND', 'SDA', 'SCL', 'MUTE_N', 'MAIN_ON', 'AMP_ON', 'INPUTS_THERE'], [-40.4, 25.6]),
  J('J3', ['V5_PLUG', 'GND'], [-47, -15.5, 90]),
  J('J4', ['MIC_P', 'GND', 'MIC_N', 'GND', 'INSTRUMENT', 'GND'], [-0.1, 25.6]),
  J('J5', ['XLR_L_HOT', 'GND', 'XLR_L_COLD'], [46.5, 11.5, 90]),
  J('J6', ['XLR_R_HOT', 'GND', 'XLR_R_COLD'], [46.5, -1.5, 90]),
  J('J7', ['AMP_TIP', 'GND', 'AMP_RING', 'GND'], [46.5, -16, 90]),
  // prettier-ignore
  J('J8', [
    'C_HEAD_LP', 'C_HEAD_LN', 'GND', 'C_HEAD_RP', 'C_HEAD_RN', 'GND',
    'C_MAIN_LP', 'C_MAIN_RP', 'GND', 'BUILT_IN',
  ], [-23.2, 25.6]),
  J('J9', ['LINE_L', 'GND', 'LINE_R', 'GND', 'GND'], [15, 25.6]),
];

const tests: readonly Item[] = [
  ...['V5', 'VPLUS', 'VMINUS', 'V3A', 'V3P', 'V3D', 'GND'].map(
    (net, i) => [net, [-36 + i * 3, -26.3]] as const,
  ),
  ['SPARE_1', [9.8, 7.6]] as const,
  ['SPARE_2', [9.8, 5]] as const,
].map(([net, at], i) => ({
  name: `TP${String(i + 1)}`,
  part: TEST_POINT,
  nets: { TEST: net },
  at,
}));

/** In the order of the drawing. */
export const BLOCKS = {
  Plugs: [...plugs, ...lines],
  Power: [...supplies, ...tests],
  'Converters out': dacs,
  'Converter in': [...adc, ...spareClock],
  Amplifiers: amplifiers,
  Sockets: sockets,
} as const satisfies Record<string, readonly Item[]>;
export const ITEMS: readonly Item[] = Object.values(BLOCKS).flat();
