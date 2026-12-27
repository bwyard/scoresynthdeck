/**
 * The parts, each checked by hand against the maker's data sheet (`sheet`). What could not be checked is in `open`.
 * Pads are in mm, seen from above, y upwards.
 */
export type Pad = readonly [
  pin: string,
  x: number,
  y: number,
  width: number,
  height: number,
  /** Only for a contact that goes through the board. */
  drill?: number,
];
/** Left, bottom, right, top. */
export type Box = readonly [number, number, number, number];
export type Part = Readonly<{
  number: string;
  sheet: string;
  /** In the order of the pin numbers. The metal plate below a chip is the last one. */
  pins: readonly string[];
  pads: readonly Pad[];
  /** What the part needs for itself. No other part may be in there. From KiCad's library. */
  room: Box;
  /** The same footprint in KiCad's own library, to compare with. */
  kicad: string;
  open?: string;
}>;

export const around = (x: number, y: number): Box => [-x, -y, x, y];

type Rows = Readonly<Record<'count' | 'pitch' | 'x' | 'width' | 'height', number>>;
/** Down on the left, and up on the right. */
const twoRows = ({ count, pitch, x, width, height }: Rows): readonly Pad[] => {
  const half = count / 2;
  const top = ((half - 1) * pitch) / 2;
  return Array.from({ length: count }, (_, i) => {
    const isLeft = i < half;
    const row = isLeft ? i : count - 1 - i;
    return [String(i + 1), isLeft ? -x : x, top - row * pitch, width, height] as const;
  });
};
/** The PCM5242: eight on each side, the first one top left, against the clock. */
const fourSides = (): readonly Pad[] =>
  Array.from({ length: 32 }, (_, i): Pad => {
    const [pin, along, x] = [String(i + 1), 1.75 - (i % 8) * 0.5, 2.4];
    const [long, short] = [0.6, 0.25];
    if (i < 8) return [pin, -x, along, long, short];
    if (i < 16) return [pin, -along, -x, short, long];
    if (i < 24) return [pin, x, -along, long, short];
    return [pin, along, x, short, long];
  });
const SOT23: readonly Pad[] = [
  ['1', -1, 0.95, 0.9, 0.8],
  ['2', -1, -0.95, 0.9, 0.8],
  ['3', 1, 0, 0.9, 0.8],
];
const UNNUMBERED =
  'The data sheet draws the contacts without numbers. 1 is taken to be the lower left one there';

export const PCM5242: Part = {
  number: 'PCM5242RHBR',
  sheet: 'https://www.ti.com/lit/ds/symlink/pcm5242.pdf',
  // prettier-ignore
  pins: [
    'XSMT', 'LDOO', 'DGND', 'DVDD', 'CPVDD', 'CAPP', 'CPGND', 'CAPM',
    'VNEG', 'OUTLP', 'OUTLN', 'OUTRN', 'OUTRP', 'AVDD', 'AGND', 'VCOM',
    'SDA', 'SCL', 'GPIO5', 'GPIO4', 'GPIO3', 'ADR2', 'MODE1', 'MODE2',
    'GPIO6', 'SCK', 'BCK', 'DIN', 'NC29', 'NC30', 'LRCK', 'ADR1', 'PLATE',
  ],
  pads: [...fourSides(), ['33', 0, 0, 3.45, 3.45]],
  room: around(3.13, 3.13),
  kicad: 'Package_DFN_QFN/Texas_RHB0032E_VQFN-32-1EP_5x5mm_P0.5mm_EP3.45x3.45mm',
};
export const PCM1865: Part = {
  number: 'PCM1865DBTR',
  sheet: 'https://www.ti.com/lit/ds/symlink/pcm1865.pdf',
  // prettier-ignore
  pins: [
    'VINL2_VIN1M', 'VINR2_VIN2M', 'VINL1_VIN1P', 'VINR1_VIN2P', 'MICBIAS', 'VREF', 'AGND', 'AVDD',
    'XO', 'XI', 'LDO', 'DGND', 'DVDD', 'IOVDD', 'SCKI', 'LRCK', 'BCK', 'DOUT', 'GPIO3', 'GPIO2',
    'GPIO1', 'GPIO0', 'SDA', 'SCL', 'AD', 'MD0', 'VINL4_VIN4M', 'VINR4_VIN3M', 'VINL3_VIN4P', 'VINR3_VIN3P',
  ],
  pads: twoRows({ count: 30, pitch: 0.5, x: 2.8625, width: 1.475, height: 0.3 }),
  room: around(3.85, 4.15),
  kicad: 'Package_SO/TSSOP-30_4.4x7.8mm_P0.5mm',
  open: 'The data sheet has no drawing of the pads. They are those of the KiCad library',
};
export const OPA1679: Part = {
  number: 'OPA1679IPWR',
  sheet: 'https://www.ti.com/lit/ds/symlink/opa1679.pdf',
  // prettier-ignore
  pins: [
    'OUTA', 'INA_N', 'INA_P', 'VPLUS', 'INB_P', 'INB_N', 'OUTB',
    'OUTC', 'INC_N', 'INC_P', 'VMINUS', 'IND_P', 'IND_N', 'OUTD',
  ],
  pads: twoRows({ count: 14, pitch: 0.65, x: 2.9, width: 1.5, height: 0.45 }),
  room: around(3.9, 2.75),
  kicad: 'Package_SO/TSSOP-14_4.4x5mm_P0.65mm',
};
export const TPS7A2033: Part = {
  number: 'TPS7A2033PDBVR',
  sheet: 'https://www.ti.com/lit/ds/symlink/tps7a20.pdf',
  pins: ['IN', 'GND', 'EN', 'NC', 'OUT'],
  pads: [
    ['1', -1.3, 0.95, 1.1, 0.6],
    ['2', -1.3, 0, 1.1, 0.6],
    ['3', -1.3, -0.95, 1.1, 0.6],
    ['4', 1.3, -0.95, 1.1, 0.6],
    ['5', 1.3, 0.95, 1.1, 0.6],
  ],
  room: around(2.05, 1.7),
  kicad: 'Package_TO_SOT_SMD/SOT-23-5',
};
export const LM27762: Part = {
  number: 'LM27762DSSR',
  sheet: 'https://www.ti.com/lit/ds/symlink/lm27762.pdf',
  // prettier-ignore
  pins: [
    'PGOOD', 'FB_PLUS', 'VIN', 'GND', 'CP', 'OUT_MINUS',
    'FB_MINUS', 'EN_MINUS', 'C1_MINUS', 'C1_PLUS', 'OUT_PLUS', 'EN_PLUS', 'PLATE',
  ],
  pads: [
    ...twoRows({ count: 12, pitch: 0.5, x: 0.95, width: 0.5, height: 0.25 }),
    ['13', 0, 0, 1, 2.65],
  ],
  room: around(1.45, 1.75),
  kicad: 'Package_SON/WSON-12-1EP_3x2mm_P0.5mm_EP1x2.65',
};
export const G6K: Part = {
  number: 'G6K-2F-Y DC5',
  sheet: 'https://omronfs.omron.com/en_US/ecb/products/pdf/en-g6k.pdf',
  // At rest 3 touches 2, and 6 touches 7.
  pins: ['COIL_PLUS', 'REST_A', 'ARM_A', 'ON_A', 'ON_B', 'ARM_B', 'REST_B', 'COIL_MINUS'],
  pads: [3.8, 0.6, -1.6, -3.8].flatMap((y, i): readonly Pad[] => [
    [String(i + 1), -3.5, y, 1.8, 0.8],
    [String(8 - i), 3.5, y, 1.8, 0.8],
  ]),
  room: around(4.65, 5.25),
  kicad: 'Relay_SMD/Relay_DPDT_Omron_G6K-2F-Y',
};
export const BAT54S: Part = {
  number: 'BAT54S-7-F',
  sheet: 'https://www.diodes.com/assets/Datasheets/ds11005.pdf',
  pins: ['ANODE', 'CATHODE', 'MIDDLE'],
  pads: SOT23,
  room: around(1.93, 1.7),
  kicad: 'Package_TO_SOT_SMD/SOT-23',
  open: UNNUMBERED,
};
export const MMBT3904: Part = {
  number: 'MMBT3904-7-F',
  sheet: 'https://www.diodes.com/assets/Datasheets/ds30036.pdf',
  pins: ['BASE', 'EMITTER', 'COLLECTOR'],
  pads: SOT23,
  room: around(1.93, 1.7),
  kicad: 'Package_TO_SOT_SMD/SOT-23',
  open: UNNUMBERED,
};
export const OSCILLATOR: Part = {
  number: 'ASE-24.576MHZ-LC-T',
  sheet: 'https://abracon.com/Oscillators/ASEseries.pdf',
  pins: ['ENABLE', 'GND', 'OUT', 'VDD'],
  pads: [
    ['1', -1.05, -0.825, 1.3, 1.1],
    ['2', 1.05, -0.825, 1.3, 1.1],
    ['3', 1.05, 0.825, 1.3, 1.1],
    ['4', -1.05, 0.825, 1.3, 1.1],
  ],
  room: around(2.1, 1.75),
  kicad: 'Oscillator/Oscillator_SMD_Abracon_ASE-4Pin_3.2x2.5mm',
  open: 'The number is put together from the table in the data sheet. Not seen in a shop yet',
};
export const CHIPS = [
  PCM5242,
  PCM1865,
  OPA1679,
  TPS7A2033,
  LM27762,
  G6K,
  BAT54S,
  MMBT3904,
  OSCILLATOR,
] as const;
