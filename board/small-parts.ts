import { around, CHIPS, type Pad, type Part } from './parts';

/** Resistors, capacitors, diodes, the fuse, plugs and test points. The same rules as in `parts.ts`. */
const twoPads = (x: number, width: number, height: number): readonly Pad[] => [
  ['1', -x, 0, width, height],
  ['2', x, 0, width, height],
];
const ENDS = ['A', 'B'] as const;

/** 2490 is written 2K49, and 49.9 is 49R9. */
const codeOf = (ohm: number) => {
  const [value, letter] = ohm < 1000 ? [ohm, 'R'] : [ohm / 1000, 'K'];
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
});
/** 1 %, 0.25 W. */
export const largeResistor = (ohm: number): Part => ({
  number: `RC1206FR-07${codeOf(ohm)}L`,
  sheet: RESISTOR_SHEET,
  pins: ENDS,
  pads: twoPads(1.4625, 1.125, 1.75),
  room: around(2.28, 1.13),
  kicad: 'Resistor_SMD/R_1206_3216Metric',
});

const X7R = 'https://content.kemet.com/datasheets/KEM_C1002_X7R_SMD.pdf';
const C0G = 'https://content.kemet.com/datasheets/KEM_C1003_C0G_SMD.pdf';
const c0603 = (number: string, sheet: string): Part => ({
  number,
  sheet,
  pins: ENDS,
  pads: twoPads(0.775, 0.9, 0.95),
  room: around(1.48, 0.73),
  kicad: 'Capacitor_SMD/C_0603_1608Metric',
});
const c0805 = (number: string, sheet: string): Part => ({
  number,
  sheet,
  pins: ENDS,
  pads: twoPads(0.95, 1, 1.45),
  room: around(1.7, 0.98),
  kicad: 'Capacitor_SMD/C_0805_2012Metric',
});
/** The small ones are of the kind that does not change with the voltage, because sound goes through them. */
export const CAPACITORS = {
  '330pF': c0603('C0603C331J5GACTU', C0G),
  '470pF': c0603('C0603C471J5GACTU', C0G),
  '1000pF': c0603('C0603C102J5GACTU', C0G),
  '100nF': c0603('C0603C104K3RACTU', X7R),
  '1uF': c0603('C0603C105K4RACTU', X7R),
  '2.2uF': c0603('C0603C225K8RACTU', X7R),
  '4.7uF': c0805('C0805C475K4RACTU', X7R),
  '10uF': c0805('C0805C106K8RACTU', X7R),
} as const;
export type Farad = keyof typeof CAPACITORS;

export const DIODE: Part = {
  number: '1N4148W-7-F',
  sheet: 'https://www.diodes.com/assets/Datasheets/ds30086.pdf',
  pins: ['CATHODE', 'ANODE'],
  pads: twoPads(1.575, 0.9, 0.95),
  room: around(2.35, 1.15),
  kicad: 'Diode_SMD/D_SOD-123',
};
export const SURGE_DIODE: Part = {
  number: 'SMAJ5.0A-E3/61',
  sheet: 'https://www.vishay.com/docs/88390/smaj50a.pdf',
  pins: ['CATHODE', 'ANODE'],
  pads: twoPads(2, 2.5, 1.8),
  room: around(3.5, 1.75),
  kicad: 'Diode_SMD/D_SMA',
  open: 'The pads are those of the KiCad library. They are larger than in the data sheet, and cover those',
};
export const FUSE: Part = {
  number: 'MF-NSMF075/8X-2',
  sheet: 'https://www.bourns.com/docs/product-datasheets/mf-nsmf.pdf',
  pins: ENDS,
  pads: twoPads(1.5, 1, 1.6),
  room: around(2.28, 1.13),
  kicad: 'Fuse/Fuse_1206_3216Metric',
};
/** Place 0,0 is contact 1. */
export const plug = (pins: readonly string[]): Part => ({
  number: `B${String(pins.length)}B-PH-K-S`,
  sheet: 'https://www.jst-mfg.com/product/pdf/eng/ePH.pdf',
  pins,
  pads: pins.map((_, i) => [String(i + 1), i * 2, 0, 1.2, 1.75, 0.75] as const),
  room: [-2.45, -3.3, pins.length * 2 + 0.45, 2.2],
  kicad: `Connector_JST/JST_PH_B${String(pins.length)}B-PH-K_1x${String(pins.length).padStart(2, '0')}_P2.00mm_Vertical`,
  open: 'The drawing of the maker could not be opened. The pads are those of the KiCad library',
});
export const TEST_POINT: Part = {
  number: 'Bare copper',
  sheet: '',
  pins: ['TEST'],
  pads: [['1', 0, 0, 1.5, 1.5]],
  room: around(1.25, 1.25),
  kicad: 'TestPoint/TestPoint_Pad_1.5x1.5mm',
};

/** One of each kind. */
export const PARTS: readonly Part[] = [
  ...CHIPS,
  resistor(10_000),
  largeResistor(200),
  ...Object.values(CAPACITORS),
  DIODE,
  SURGE_DIODE,
  FUSE,
  plug(['A', 'B', 'C']),
  plug(Array.from({ length: 12 }, (_, i) => `P${String(i + 1)}`)),
  TEST_POINT,
];
