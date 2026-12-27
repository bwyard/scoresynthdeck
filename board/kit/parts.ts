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
/** What a contact does, in the words of KiCad. Everything that is not named here is passive. */
type Kinds = Readonly<
  Partial<
    Record<
      'input' | 'output' | 'bidirectional' | 'open_collector' | 'power_in' | 'power_out',
      readonly string[]
    >
  >
>;
export type Part = Readonly<{
  number: string;
  sheet: string;
  /** In the order of the pin numbers. The metal plate below a chip is the last one. */
  pins: readonly string[];
  pads: readonly Pad[];
  /** What the part needs for itself. No other part may be in there. From KiCad's library. */
  room: Box;
  /** The same footprint in KiCad's own library, to compare with. `Own/` when KiCad has none. */
  kicad: string;
  kinds?: Kinds;
  /** The metal plate below a chip gets its solder in windows, and holes to the ground below. From the maker's drawing. */
  plate?: Readonly<{
    windows: readonly Box[];
    vias: readonly (readonly [number, number])[];
    /** More copper of the plate, outside the large rectangle. */
    fins?: readonly Pad[];
  }>;
  /** More copper with solder for a contact that is not a plain rectangle. */
  legs?: readonly Pad[];
  /** Large contacts that get their solder in windows, from the maker's drawing. */
  bars?: Readonly<{ pins: readonly string[]; windows: readonly Box[] }>;
  /** Contact 1 has to be seen on the board. For parts with two ends: does it matter which way round? */
  isPolar?: boolean;
  /** Above the board, at most, in mm. Plugs with the other half in. */
  height: number;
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
/** Around the middle, each with this half width and height. */
const windows = (
  at: readonly (readonly [number, number])[],
  [x, y]: readonly [number, number],
): readonly Box[] => at.map(([cx, cy]) => [cx - x, cy - y, cx + x, cy + y]);
const corners = (d: number) =>
  [
    [-d, d],
    [d, d],
    [-d, -d],
    [d, -d],
  ] as const;
/** One in the middle and four around it. They are between the windows, so no solder runs away through them. */
const cross = (d: number) =>
  [
    [0, 0],
    [-d, 0],
    [d, 0],
    [0, -d],
    [0, d],
  ] as const;
/**
 * TI's pads, TLV803E SLVSES2J page 43. They reach further than those of onsemi for the BAT54S (Rev. 18 page 4) and stay
 * inside those for the MMBT3904 (Rev. 1.1.0 page 12), so one drawing is right for all three.
 */
const SOT23: readonly Pad[] = [
  ['1', -1.05, 0.95, 1.3, 0.6],
  ['2', -1.05, -0.95, 1.3, 0.6],
  ['3', 1.05, 0, 1.3, 0.6],
];
const SOT23_5: readonly Pad[] = [
  ['1', -1.3, 0.95, 1.1, 0.6],
  ['2', -1.3, 0, 1.1, 0.6],
  ['3', -1.3, -0.95, 1.1, 0.6],
  ['4', 1.3, -0.95, 1.1, 0.6],
  ['5', 1.3, 0.95, 1.1, 0.6],
];

/**
 * Do not "correct" the contacts for I2C. They are those of the table on pages 4 and 5 (SDA 17, SCL 18, ADR2 22, ADR1 32), of
 * the example on page 60 and of the evaluation board (SLAU592A page 7). Table 38 on page 57 has the numbers of another
 * package (11, 12, 16, 24), and is wrong for this one.
 */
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
  kinds: {
    input: ['XSMT', 'SCL', 'ADR1', 'ADR2', 'MODE1', 'MODE2', 'SCK', 'DIN'],
    bidirectional: ['SDA', 'BCK', 'LRCK', 'GPIO3', 'GPIO4', 'GPIO5', 'GPIO6'],
    output: ['OUTLP', 'OUTLN', 'OUTRN', 'OUTRP'],
    power_in: ['AVDD', 'CPVDD', 'DVDD', 'AGND', 'CPGND', 'DGND'],
  },
  plate: { windows: windows(corners(0.845), [0.745, 0.745]), vias: cross(1.475) },
  height: 1,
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
  pads: twoRows({ count: 30, pitch: 0.5, x: 2.9, width: 1.5, height: 0.3 }),
  room: around(3.85, 4.15),
  kicad: 'Package_SO/TSSOP-30_4.4x7.8mm_P0.5mm',
  kinds: {
    input: ['SCKI', 'SCL', 'AD', 'MD0', 'XI'],
    bidirectional: ['SDA', 'BCK', 'LRCK', 'GPIO0', 'GPIO1', 'GPIO2', 'GPIO3'],
    output: ['DOUT', 'MICBIAS', 'XO'],
    power_in: ['AVDD', 'DVDD', 'IOVDD', 'AGND', 'DGND'],
  },
  height: 1.2,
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
  kinds: {
    input: ['INA_N', 'INA_P', 'INB_N', 'INB_P', 'INC_N', 'INC_P', 'IND_N', 'IND_P'],
    output: ['OUTA', 'OUTB', 'OUTC', 'OUTD'],
    power_in: ['VPLUS', 'VMINUS'],
  },
  height: 1.2,
};
/** One amplifier, the same as in the OPA1679. SBOS855E page 3. */
export const OPA1677: Part = {
  number: 'OPA1677DBVR',
  sheet: 'https://www.ti.com/lit/ds/symlink/opa1677.pdf',
  pins: ['OUT', 'VMINUS', 'IN_P', 'IN_N', 'VPLUS'],
  pads: SOT23_5,
  room: around(2.05, 1.7),
  kicad: 'Package_TO_SOT_SMD/SOT-23-5',
  kinds: { input: ['IN_P', 'IN_N'], output: ['OUT'], power_in: ['VPLUS', 'VMINUS'] },
  height: 1.45,
};
/** Four switches for sound, each between two sources. Low picks B. SCDS442C pages 3 and 27. TI calls its supplies VDD and VSS. VSS is
 * -6 V here, and KiCad takes that name for a ground, so they are called as in the amplifiers. */
export const TMUX6234: Part = {
  number: 'TMUX6234PWR',
  sheet: 'https://www.ti.com/lit/ds/symlink/tmux6234.pdf',
  // prettier-ignore
  pins: [
    'SEL1', 'S1A', 'D1', 'S1B', 'VMINUS', 'GND', 'S2B', 'D2', 'S2A', 'SEL2',
    'SEL3', 'S3A', 'D3', 'S3B', 'EN_N', 'VPLUS', 'S4B', 'D4', 'S4A', 'SEL4',
  ],
  pads: twoRows({ count: 20, pitch: 0.65, x: 2.9, width: 1.5, height: 0.45 }),
  room: around(3.85, 3.5),
  kicad: 'Package_SO/TSSOP-20_4.4x6.5mm_P0.65mm',
  kinds: {
    input: ['SEL1', 'SEL2', 'SEL3', 'SEL4', 'EN_N'],
    power_in: ['VPLUS', 'VMINUS', 'GND'],
  },
  height: 1.2,
};
/** One such switch. Low picks S1. SCDS420E pages 3 and 32, and page 50 for the pads. */
export const TMUX6219: Part = {
  number: 'TMUX6219DGKR',
  sheet: 'https://www.ti.com/lit/ds/symlink/tmux6219.pdf',
  pins: ['D', 'S1', 'GND', 'VPLUS', 'EN', 'SEL', 'VMINUS', 'S2'],
  pads: twoRows({ count: 8, pitch: 0.65, x: 2.2, width: 1.4, height: 0.45 }),
  room: around(3.18, 1.75),
  kicad: 'Package_SO/VSSOP-8_3x3mm_P0.65mm',
  kinds: { input: ['EN', 'SEL'], power_in: ['VPLUS', 'VMINUS', 'GND'] },
  height: 1.1,
};
export const TPS7A2033: Part = {
  number: 'TPS7A2033PDBVR',
  sheet: 'https://www.ti.com/lit/ds/symlink/tps7a20.pdf',
  pins: ['IN', 'GND', 'EN', 'NC', 'OUT'],
  pads: SOT23_5,
  room: around(2.05, 1.7),
  kicad: 'Package_TO_SOT_SMD/SOT-23-5',
  kinds: { input: ['EN'], power_in: ['IN', 'GND'], power_out: ['OUT'] },
  height: 1.45,
};
/**
 * Lets the 5 V in slowly, and cuts them off when there is too little, too much, or too much current. SLVSFC9C pages 5
 * and 6 (contacts), 72 to 74 (package RPW0010A, copper and solder). KiCad has no footprint for it.
 */
export const TPS259474: Part = {
  number: 'TPS259474ARPWR',
  sheet: 'https://www.ti.com/lit/ds/symlink/tps25947.pdf',
  pins: ['ENUV', 'OVLO', 'PG', 'PGTH', 'IN', 'OUT', 'DVDT', 'GND', 'ILM', 'ITIMER'],
  pads: [
    ['1', -0.9, 0.7, 0.6, 0.3],
    ['2', -0.9, 0.225, 0.6, 0.25],
    ['3', -0.9, -0.225, 0.6, 0.25],
    ['4', -0.9, -0.7, 0.6, 0.3],
    ['5', -0.25, 0, 0.3, 2.4],
    ['6', 0.25, 0, 0.3, 2.4],
    ['7', 0.9, -0.7, 0.6, 0.3],
    ['8', 0.9, -0.225, 0.6, 0.25],
    ['9', 0.9, 0.225, 0.6, 0.25],
    ['10', 0.9, 0.7, 0.6, 0.3],
  ],
  legs: [
    ['1', -0.725, 0.875, 0.25, 0.65],
    ['4', -0.725, -0.875, 0.25, 0.65],
    ['7', 0.725, -0.875, 0.25, 0.65],
    ['10', 0.725, 0.875, 0.25, 0.65],
  ],
  bars: {
    pins: ['5', '6'],
    windows: windows(
      [
        [-0.25, 0.63],
        [-0.25, -0.63],
        [0.25, 0.63],
        [0.25, -0.63],
      ],
      [0.14, 0.53],
    ),
  },
  room: around(1.6, 1.6),
  kicad: 'Own/Texas_RPW0010A_VQFN-HR-10_2x2mm',
  kinds: {
    input: ['ENUV', 'OVLO', 'PGTH'],
    open_collector: ['PG'],
    power_in: ['IN', 'GND'],
    power_out: ['OUT'],
  },
  height: 1,
};
/** Six on each side, the first one top left, against the clock. */
const sixASide = (): readonly Pad[] =>
  Array.from({ length: 24 }, (_, i): Pad => {
    const [pin, along, x] = [String(i + 1), 1.25 - (i % 6) * 0.5, 1.9];
    const [long, short] = [0.6, 0.25];
    if (i < 6) return [pin, -x, along, long, short];
    if (i < 12) return [pin, -along, -x, short, long];
    if (i < 18) return [pin, x, -along, long, short];
    return [pin, along, x, short, long];
  });
export const TPS65130: Part = {
  number: 'TPS65130RGER',
  sheet: 'https://www.ti.com/lit/ds/symlink/tps65130.pdf',
  // prettier-ignore
  pins: [
    'INP_1', 'PGND_2', 'PGND_3', 'VIN', 'INN_5', 'INN_6',
    'BSW', 'ENP', 'PSP', 'ENN', 'PSN', 'NC12',
    'OUTN_13', 'OUTN_14', 'VNEG', 'FBN', 'VREF', 'CN',
    'AGND', 'NC20', 'CP', 'FBP', 'VPOS', 'INP_24', 'PLATE',
  ],
  pads: [...sixASide(), ['25', 0, 0, 2.45, 2.45]],
  room: around(2.63, 2.63),
  kicad: 'Package_DFN_QFN/VQFN-24-1EP_4x4mm_P0.5mm_EP2.45x2.45mm',
  kinds: {
    input: ['ENP', 'PSP', 'ENN', 'PSN', 'FBN', 'FBP'],
    power_in: ['VIN', 'INN_5', 'INN_6', 'AGND', 'PGND_2', 'PGND_3'],
  },
  plate: { windows: windows(corners(0.64), [0.54, 0.54]), vias: cross(0.975) },
  height: 1,
};
export const TPS7A39: Part = {
  number: 'TPS7A3901DSCR',
  sheet: 'https://www.ti.com/lit/ds/symlink/tps7a39.pdf',
  // prettier-ignore
  pins: ['INP', 'EN', 'NR_SS', 'GND', 'INN', 'OUTN', 'FBN', 'BUF', 'FBP', 'OUTP', 'PLATE'],
  pads: [
    ...twoRows({ count: 10, pitch: 0.5, x: 1.4, width: 0.6, height: 0.24 }),
    ['11', 0, 0, 1.65, 2.4],
  ],
  room: around(2.15, 2.15),
  kicad: 'Package_SON/Texas_DSC0010J',
  kinds: {
    input: ['EN', 'FBP', 'FBN'],
    output: ['BUF'],
    power_in: ['INP', 'INN', 'GND'],
    power_out: ['OUTP', 'OUTN'],
  },
  plate: {
    windows: [
      ...windows(
        [
          [0, 0.63],
          [0, -0.63],
        ],
        [0.75, 0.53],
      ),
      ...windows(
        [
          [-0.25, 1.53],
          [0.25, 1.53],
          [-0.25, -1.53],
          [0.25, -1.53],
        ],
        [0.125, 0.17],
      ),
    ],
    // TI draws two more, below the solder. Those would have to be filled.
    vias: [
      [-0.575, 0],
      [0.575, 0],
    ],
    fins: [
      ['11', -0.25, 1.45, 0.25, 0.5],
      ['11', 0.25, 1.45, 0.25, 0.5],
      ['11', -0.25, -1.45, 0.25, 0.5],
      ['11', 0.25, -1.45, 0.25, 0.5],
    ],
  },
  height: 0.8,
};
/** Eight switches that let go when the board has no power, so that the Pi cannot feed it through a clock line. */
export const SN74CBTLV3245A: Part = {
  number: 'SN74CBTLV3245APWR',
  sheet: 'https://www.ti.com/lit/ds/symlink/sn74cbtlv3245a.pdf',
  // prettier-ignore
  pins: [
    'NC1', 'A1', 'A2', 'A3', 'A4', 'A5', 'A6', 'A7', 'A8', 'GND',
    'B8', 'B7', 'B6', 'B5', 'B4', 'B3', 'B2', 'B1', 'OE_N', 'VCC',
  ],
  pads: twoRows({ count: 20, pitch: 0.65, x: 2.9, width: 1.5, height: 0.45 }),
  room: around(3.85, 3.5),
  kicad: 'Package_SO/TSSOP-20_4.4x6.5mm_P0.65mm',
  kinds: {
    input: ['OE_N'],
    power_in: ['VCC', 'GND'],
  },
  height: 1.2,
};
export const SN74LVC08A: Part = {
  number: 'SN74LVC08APWR',
  sheet: 'https://www.ti.com/lit/ds/symlink/sn74lvc08a.pdf',
  // prettier-ignore
  pins: ['1A', '1B', '1Y', '2A', '2B', '2Y', 'GND', '3Y', '3A', '3B', '4Y', '4A', '4B', 'VCC'],
  pads: twoRows({ count: 14, pitch: 0.65, x: 2.9, width: 1.5, height: 0.45 }),
  room: around(3.9, 2.75),
  kicad: 'Package_SO/TSSOP-14_4.4x5mm_P0.65mm',
  kinds: {
    input: ['1A', '1B', '2A', '2B', '3A', '3B', '4A', '4B'],
    output: ['1Y', '2Y', '3Y', '4Y'],
    power_in: ['VCC', 'GND'],
  },
  height: 1.2,
};
/**
 * Two buffers whose inputs may be as slow as they like. The gates and the flip-flop may not: 8 ns for each volt (SCAS283W
 * page 6) and 10 (SCES560H page 5). Contacts: SCES381O page 3.
 */
export const SN74LVC2G17: Part = {
  number: 'SN74LVC2G17DBVR',
  sheet: 'https://www.ti.com/lit/ds/symlink/sn74lvc2g17.pdf',
  pins: ['1A', 'GND', '2A', '2Y', 'VCC', '1Y'],
  pads: twoRows({ count: 6, pitch: 0.95, x: 1.3, width: 1.1, height: 0.6 }),
  room: around(2.05, 1.7),
  kicad: 'Package_TO_SOT_SMD/SOT-23-6',
  kinds: { input: ['1A', '2A'], output: ['1Y', '2Y'], power_in: ['VCC', 'GND'] },
  height: 1.45,
};
/** Gives the clock of the oscillator to four chips. The oscillator alone may only drive 15 pF. SNAS791D page 3. */
export const LMK1C1104: Part = {
  number: 'LMK1C1104PWR',
  sheet: 'https://www.ti.com/lit/ds/symlink/lmk1c1104.pdf',
  pins: ['CLKIN', '1G', 'Y0', 'GND', 'Y2', 'VDD', 'Y3', 'Y1'],
  pads: twoRows({ count: 8, pitch: 0.65, x: 2.9, width: 1.5, height: 0.45 }),
  room: around(3.85, 1.75),
  kicad: 'Package_SO/TSSOP-8_4.4x3mm_P0.65mm',
  kinds: { input: ['CLKIN', '1G'], output: ['Y0', 'Y1', 'Y2', 'Y3'], power_in: ['VDD', 'GND'] },
  height: 1.2,
};
/** Remembers that the program has asked for sound since the last time the power was not good. */
export const SN74LVC1G175: Part = {
  number: 'SN74LVC1G175DBVR',
  sheet: 'https://www.ti.com/lit/ds/symlink/sn74lvc1g175.pdf',
  pins: ['CLK', 'GND', 'D', 'Q', 'VCC', 'CLR_N'],
  pads: twoRows({ count: 6, pitch: 0.95, x: 1.3, width: 1.1, height: 0.6 }),
  room: around(2.05, 1.7),
  kicad: 'Package_TO_SOT_SMD/SOT-23-6',
  kinds: { input: ['CLK', 'D', 'CLR_N'], output: ['Q'], power_in: ['VCC', 'GND'] },
  height: 1.45,
};
/** Says "not good" while 3.3 V is below 2.93 V, and 0.2 seconds longer. */
export const TLV803E: Part = {
  number: 'TLV803EA29DBZR',
  sheet: 'https://www.ti.com/lit/ds/symlink/tlv803e.pdf',
  pins: ['GND', 'RESET_N', 'VDD'],
  pads: SOT23,
  room: around(1.93, 1.7),
  kicad: 'Package_TO_SOT_SMD/SOT-23',
  kinds: { open_collector: ['RESET_N'], power_in: ['VDD', 'GND'] },
  height: 1.12,
};
export const G6K: Part = {
  number: 'G6K-2F-Y DC4.5',
  sheet: 'https://omronfs.omron.com/en_US/ecb/products/pdf/en-g6k.pdf',
  // At rest 3 touches 2, and 6 touches 7.
  pins: ['COIL_PLUS', 'REST_A', 'ARM_A', 'ON_A', 'ON_B', 'ARM_B', 'REST_B', 'COIL_MINUS'],
  pads: [3.8, 0.6, -1.6, -3.8].flatMap((y, i): readonly Pad[] => [
    [String(i + 1), -3.5, y, 1.8, 0.8],
    [String(8 - i), 3.5, y, 1.8, 0.8],
  ]),
  room: around(4.65, 5.25),
  kicad: 'Relay_SMD/Relay_DPDT_Omron_G6K-2F-Y',
  height: 5.4,
};
export const BAT54S: Part = {
  number: 'BAT54SLT1G',
  sheet: 'https://www.onsemi.com/download/data-sheet/pdf/bat54slt1-d.pdf',
  pins: ['ANODE', 'CATHODE', 'MIDDLE'],
  pads: SOT23,
  room: around(1.93, 1.7),
  kicad: 'Package_TO_SOT_SMD/SOT-23',
  height: 1.2,
};
export const MMBT3904: Part = {
  number: 'MMBT3904',
  sheet: 'https://www.onsemi.com/download/data-sheet/pdf/pzt3904-d.pdf',
  pins: ['BASE', 'EMITTER', 'COLLECTOR'],
  pads: SOT23,
  room: around(1.93, 1.7),
  kicad: 'Package_TO_SOT_SMD/SOT-23',
  height: 1.2,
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
  kinds: { input: ['ENABLE'], output: ['OUT'], power_in: ['VDD', 'GND'] },
  height: 1.2,
};
export const CHIPS = [
  PCM5242,
  PCM1865,
  OPA1679,
  OPA1677,
  TMUX6234,
  TMUX6219,
  TPS7A2033,
  TPS259474,
  TPS65130,
  TPS7A39,
  SN74CBTLV3245A,
  SN74LVC08A,
  SN74LVC1G175,
  SN74LVC2G17,
  LMK1C1104,
  TLV803E,
  G6K,
  BAT54S,
  MMBT3904,
  OSCILLATOR,
] as const;
