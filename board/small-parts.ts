import { around, CHIPS, type Pad, type Part } from './parts';

/** Resistors, capacitors, diodes, coils, plugs and test points. The same rules as in `parts.ts`. */
const twoPads = (x: number, width: number, height: number): readonly Pad[] => [
  ['1', -x, 0, width, height],
  ['2', x, 0, width, height],
];
const ENDS = ['A', 'B'] as const;

/** 2490 is written 2K49, 49.9 is 49R9, and a million is 1M. */
const codeOf = (ohm: number) => {
  const large = ohm < 1_000_000 ? ([ohm / 1000, 'K'] as const) : ([ohm / 1_000_000, 'M'] as const);
  const [value, letter] = ohm < 1000 ? ([ohm, 'R'] as const) : large;
  const [whole = '', rest = ''] = String(value).split('.');
  return `${whole}${letter}${rest}`;
};
const RESISTOR_SHEET =
  'https://www.yageogroup.com/content/datasheet/asset/file/PYU-RC_GROUP_51_ROHS_L';
/** 1 %, 0.1 W. */
export const resistor = (ohm: number): Part => ({
  number: `RC0603FR-07${codeOf(ohm)}L`,
  sheet: RESISTOR_SHEET,
  pins: ENDS,
  pads: twoPads(0.825, 0.8, 0.95),
  room: around(1.48, 0.73),
  kicad: 'Resistor_SMD/R_0603_1608Metric',
  height: 0.55,
});
/**
 * 0.1 %, 25 ppm for each degree, 0.1 W, made of a thin film of metal: for the way of the sound, and where the value has to
 * be exact. RT series V.17 pages 2 and 5.
 */
export const fineResistor = (ohm: number): Part => ({
  ...resistor(ohm),
  number: `RT0603BRD07${codeOf(ohm)}L`,
  sheet: 'https://www.yageogroup.com/content/datasheet/asset/file/PYU-RT_1-TO-0-01_ROHS_L',
});
/** 1 %, 0.25 W. */
export const largeResistor = (ohm: number): Part => ({
  number: `RC1206FR-07${codeOf(ohm)}L`,
  sheet: RESISTOR_SHEET,
  pins: ENDS,
  pads: twoPads(1.4625, 1.125, 1.75),
  room: around(2.28, 1.13),
  kicad: 'Resistor_SMD/R_1206_3216Metric',
  height: 0.65,
});

const C0G = 'https://content.kemet.com/datasheets/KEM_C1003_C0G_SMD.pdf';
/** The page of the maker shows how much each one loses under voltage. `limits.ts` counts with that. */
const samsung = (number: string) => `https://product.samsungsem.com/mlcc/${number.slice(0, -1)}.do`;
type Shape = Pick<Part, 'pads' | 'room' | 'kicad' | 'height'>;
const SHAPES = {
  '0603': {
    pads: twoPads(0.775, 0.9, 0.95),
    room: around(1.48, 0.73),
    kicad: 'Capacitor_SMD/C_0603_1608Metric',
    height: 0.95,
  },
  '0805': {
    pads: twoPads(0.95, 1, 1.45),
    room: around(1.7, 0.98),
    kicad: 'Capacitor_SMD/C_0805_2012Metric',
    height: 1.45,
  },
  '1206': {
    pads: twoPads(1.475, 1.15, 1.8),
    room: around(2.3, 1.15),
    kicad: 'Capacitor_SMD/C_1206_3216Metric',
    height: 1.8,
  },
  '1210': {
    pads: twoPads(1.475, 1.15, 2.7),
    room: around(2.3, 1.6),
    kicad: 'Capacitor_SMD/C_1210_3225Metric',
    height: 2.8,
  },
} as const satisfies Record<string, Shape>;
type Capacitor = Part & Readonly<{ kind: 'C0G' | 'X7R'; size: keyof typeof SHAPES; volt: number }>;
const c0g = (number: string): Capacitor => ({
  ...{ number, sheet: C0G, pins: ENDS, ...SHAPES['0603'] },
  ...{ kind: 'C0G', size: '0603', volt: 50 },
});
const x7r = (number: string, size: keyof typeof SHAPES, volt: number): Capacitor => ({
  ...{ number, sheet: samsung(number), pins: ENDS, ...SHAPES[size] },
  ...{ kind: 'X7R', size, volt },
});
/** C0G keeps its value under voltage, so those are in the way of the sound. X7R does not, so those are chosen large. */
export const CAPACITORS = {
  '10pF': c0g('C0603C100J5GACTU'),
  '100pF': c0g('C0603C101J5GACTU'),
  '150pF': c0g('C0603C151J5GACTU'),
  '330pF': c0g('C0603C331J5GACTU'),
  '470pF': c0g('C0603C471J5GACTU'),
  '1000pF': c0g('C0603C102J5GACTU'),
  '4.7nF': x7r('CL10B472KB8NNNC', '0603', 50),
  '10nF': x7r('CL10B103KB8NNNC', '0603', 50),
  '100nF': x7r('CL10B104KB8NNNC', '0603', 50),
  '220nF': x7r('CL10B224KA8NNNC', '0603', 25),
  '1uF': x7r('CL10B105KA8NNNC', '0603', 25),
  '2.2uF': x7r('CL10B225KP8NNNC', '0603', 10),
  '4.7uF': x7r('CL21B475KAFNNNE', '0805', 25),
  '10uF': x7r('CL21B106KOQNNNE', '0805', 16),
  '10uF 25V': x7r('CL31B106KAHNNNE', '1206', 25),
  '22uF 25V': x7r('CL32B226KAJNNNE', '1210', 25),
} as const;
export type Farad = keyof typeof CAPACITORS;
/**
 * A polymer capacitor. For a long life its maker wants less on it than its rated voltage: `share` of that, up to 105 °C.
 */
type Polymer = Part & Readonly<{ volt: number; share: number }>;
/**
 * Holds the 5 V steady, and takes the ringing out of the ferrites. Its first contact is plus. KEMET T2076 of 2026-12-03,
 * page 24: 100 uF, 10 V, 55 mOhm, 1.52 A of ripple, category 6. Page 33: 80 % in category 6. Page 36, table 2: pads of
 * case B, density level B.
 */
export const LARGE_CAPACITOR: Polymer = {
  number: 'T520B107M010ATE055',
  volt: 10,
  share: 0.8,
  sheet: 'https://content.kemet.com/datasheets/KEM_T2076_T52X-530.pdf',
  pins: ['PLUS', 'MINUS'],
  pads: twoPads(1.46, 1.8, 2.23),
  room: around(2.61, 1.75),
  kicad: 'Capacitor_Tantalum_SMD/CP_EIA-3528-21_Kemet-B',
  isPolar: true,
  height: 2.1,
};

/**
 * Not fitted: only if the first board clicks when somebody pulls the power. Panasonic, catalog of 2026-04, FT series. Page 78:
 * 1500 uF, 20 % more or less, 10 V, 60 mOhm and 1.19 A of ripple at 100 kHz, 5000 hours at 105 °C. Page 76: 10 mm wide, 10.5
 * high and 12 long at most, and up to 30 % less capacity at the end of that life. Page 11: pads for size G.
 */
export const HUGE_CAPACITOR: Part = {
  number: 'EEE-FT1A152GP',
  sheet: 'https://industrial.panasonic.com/cdbs/www-data/pdf/RDE0000/RDE0000COL99.pdf',
  pins: ['PLUS', 'MINUS'],
  pads: twoPads(4.35, 4.1, 2),
  room: around(6.65, 5.5),
  kicad: 'Capacitor_SMD/CP_Elec_10x10.5',
  isPolar: true,
  height: 10.5,
};

/** Every one of its kind belongs in here: a test looks at what each gets. */
export const POLYMERS: readonly Polymer[] = [LARGE_CAPACITOR];

export const DIODE: Part = {
  number: '1N4148W-7-F',
  sheet: 'https://www.diodes.com/assets/Datasheets/ds30086.pdf',
  pins: ['CATHODE', 'ANODE'],
  pads: twoPads(1.575, 0.9, 0.95),
  room: around(2.35, 1.15),
  kicad: 'Diode_SMD/D_SOD-123',
  isPolar: true,
  height: 1.35,
};
/** Vishay asks for pads of 1.52 x 1.68 mm at least, and at most 1.88 mm between them. */
const SMA: Pick<Part, 'pins' | 'pads' | 'room' | 'kicad' | 'isPolar' | 'height'> = {
  pins: ['CATHODE', 'ANODE'],
  pads: twoPads(2, 2.5, 1.8),
  room: around(3.5, 1.75),
  kicad: 'Diode_SMD/D_SMA',
  isPolar: true,
  height: 2.29,
};
const SURGE_SHEET = 'https://www.vishay.com/docs/88390/smaj50a.pdf';
/** On 5 V. Passes nothing up to 6 V, and holds a surge at 10.3 V. */
export const SURGE_DIODE_6V: Part = { ...SMA, number: 'SMAJ6.0A-E3/61', sheet: SURGE_SHEET };
/** On the two supplies of the amplifiers. Passes nothing up to 6.5 V, and holds a surge at 11.2 V. */
export const SURGE_DIODE_6V5: Part = { ...SMA, number: 'SMAJ6.5A-E3/61', sheet: SURGE_SHEET };
export const SCHOTTKY: Part = {
  ...SMA,
  number: 'SS14-E3/61T',
  sheet: 'https://www.vishay.com/docs/88746/ss12.pdf',
};
export const INDUCTOR: Part = {
  number: 'SRN4018-4R7M',
  sheet: 'https://www.bourns.com/docs/product-datasheets/srn4018.pdf',
  pins: ENDS,
  pads: twoPads(1.525, 1.5, 3.6),
  room: around(2.53, 2.25),
  kicad: 'Inductor_SMD/L_Bourns-SRN4018',
  height: 1.8,
};
/** Keeps the edges of the switching supply out of the wires. 60 ohm at 100 MHz, 0.02 ohm for the supply itself. Pads: page 5. */
export const FERRITE: Part = {
  number: 'MH2029-600Y',
  sheet: 'https://www.bourns.com/docs/product-datasheets/mh.pdf',
  pins: ENDS,
  pads: twoPads(1, 1, 1),
  room: around(1.75, 0.85),
  kicad: 'Inductor_SMD/L_0805_2012Metric',
  height: 1.1,
};
/** Place 0,0 is contact 1. */
export const plug = (pins: readonly string[]): Part => ({
  number: `B${String(pins.length)}B-PH-K-S`,
  // The page of the maker refuses programs. This is its sheet, at a shop that has the plugs.
  sheet: 'https://cdn.sparkfun.com/assets/0/e/f/7/2/ePH.pdf',
  pins,
  pads: pins.map((_, i) => [String(i + 1), i * 2, 0, 1.2, 1.75, 0.75] as const),
  room: [-2.45, -3.3, pins.length * 2 + 0.45, 2.2],
  kicad: `Connector_JST/JST_PH_B${String(pins.length)}B-PH-K_1x${String(pins.length).padStart(2, '0')}_P2.00mm_Vertical`,
  height: 8,
});
export const TEST_POINT: Part = {
  number: 'Bare copper',
  sheet: '',
  pins: ['TEST'],
  pads: [['1', 0, 0, 1.5, 1.5]],
  room: around(1.25, 1.25),
  kicad: 'TestPoint/TestPoint_Pad_1.5x1.5mm',
  height: 0,
};

/** One of each kind. */
export const PARTS: readonly Part[] = [
  ...CHIPS,
  resistor(10_000),
  fineResistor(10_000),
  largeResistor(200),
  ...Object.values(CAPACITORS),
  DIODE,
  LARGE_CAPACITOR,
  SURGE_DIODE_6V,
  SURGE_DIODE_6V5,
  SCHOTTKY,
  INDUCTOR,
  FERRITE,
  plug(['A', 'B', 'C']),
  plug(Array.from({ length: 12 }, (_, i) => `P${String(i + 1)}`)),
  TEST_POINT,
];
