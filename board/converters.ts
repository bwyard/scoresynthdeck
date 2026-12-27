import { C, type Item, move, type Place, R } from './item';
import { LINE_IN } from './limits';
import { OSCILLATOR, PCM1865, PCM5242 } from './parts';

/** Keeps the edges of the clocks from ringing. The usual value, to be looked at on the first board. */
export const LINE_OHM = 33;
/** Between the converter and the Pi. When the Pi has no power this keeps the current into its contacts below 15 mA. */
const TO_PI = 220;
/** In front of the inputs of the other boards. Small next to the 10 000 of the converter, it only limits a fault. */
const FROM_BOARD = 1_000;
/** Keeps an input at 0 V while its plug is empty. */
const EMPTY = 100_000;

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
        ...{ LDOO: `DAC_${n}_LDO`, CAPP: `DAC_${n}_FLY_P`, CAPM: `DAC_${n}_FLY_N` },
        VNEG: `DAC_${n}_NEG`,
        // I2C, and the outputs around 0 V.
        ...{ MODE1: 'GND', MODE2: 'V3D', VCOM: 'GND', PLATE: 'GND' },
        ...{ GPIO3: null, GPIO4: null, GPIO5: null, GPIO6: null, NC29: null, NC30: null },
      },
      at: [0, 0],
    },
    C(`C${n}01`, '1uF', ['GND', `DAC_${n}_LDO`], [-4.9, 2.9]),
    C(`C${n}02`, '100nF', ['GND', 'V3D'], [-4.9, 1.15]),
    C(`C${n}03`, '10uF', ['GND', 'V3D'], [-8.4, 2]),
    C(`C${n}04`, '100nF', ['GND', 'V3P'], [-4.9, -0.6]),
    C(`C${n}05`, '2.2uF', ['GND', 'V3P'], [-8.2, -0.1]),
    C(`C${n}06`, '2.2uF', [`DAC_${n}_FLY_N`, `DAC_${n}_FLY_P`], [-4.15, -3.1, 90]),
    C(`C${n}07`, '2.2uF', ['GND', `DAC_${n}_NEG`], [-2.4, -4.9, 90]),
    C(`C${n}08`, '100nF', ['GND', 'V3A'], [1.1, -4.9, 90]),
    C(`C${n}09`, '10uF', ['GND', 'V3A'], [3.1, -5.1, 90]),
  ]);
};
export const DACS: readonly Item[] = [
  ...dac({
    ...{ nr: 1, data: 'DATA_MAIN', adr1: 'V3D', adr2: 'GND', at: [3, 4, 90] },
    out: ['MAIN_L_P', 'MAIN_L_N', 'MAIN_R_N', 'MAIN_R_P'],
  }),
  ...dac({
    ...{ nr: 2, data: 'DATA_HEAD', adr1: 'GND', adr2: 'GND', at: [-14, 4, 90] },
    out: ['HEAD_L_P', 'HEAD_L_N', 'HEAD_R_N', 'HEAD_R_P'],
  }),
  ...dac({
    ...{ nr: 3, data: 'DATA_AMP', adr1: 'GND', adr2: 'V3D', at: [3, -12, 90] },
    out: [null, 'AMP_L_N', 'AMP_R_N', null],
  }),
];

const ROWS = [6.1, 9.6, 12.85] as const;
const columnAt = (i: number) => -7.6 + i * 2.25;
/** One of the two contacts that Line in uses for each side. */
const lineTap = (n: string, ends: readonly [string, string, string], i: number) => {
  const [line, node, pin] = ends;
  return [
    R(`R4${n}`, LINE_IN.loud.series, [node, line], [columnAt(i), ROWS[1], 90]),
    C(`C4${n}`, '10uF', [pin, node], [columnAt(i), ROWS[0], 90]),
  ];
};
/** An input that comes from another board. */
const boardIn = (n: string, ends: readonly [string, string], i: number) => {
  const [name, pin] = ends;
  return [
    R(`R4${n}`, EMPTY, [name, 'GND'], [columnAt(i), ROWS[2], 90]),
    R(`R4${String(Number(n) + 10)}`, FROM_BOARD, [`${name}_IN`, name], [columnAt(i), ROWS[1], 90]),
    C(`C4${n}`, '10uF', [pin, `${name}_IN`], [columnAt(i), ROWS[0], 90]),
  ];
};
/** The PCM1865. Its address is 0x4a. The program picks the contacts. */
export const ADC: readonly Item[] = move(
  [1, 14],
  [
    {
      name: 'U4',
      part: PCM1865,
      nets: {
        ...{ VINL1_VIN1P: 'ADC_MIC_P', VINL2_VIN1M: 'ADC_MIC_N' },
        ...{ VINR1_VIN2P: 'ADC_INSTRUMENT', VINR2_VIN2M: 'ADC_BUILT_IN' },
        ...{ VINL3_VIN4P: 'ADC_LOUD_L', VINR3_VIN3P: 'ADC_LOUD_R' },
        ...{ VINL4_VIN4M: 'ADC_NORMAL_L', VINR4_VIN3M: 'ADC_NORMAL_R' },
        ...{ BCK: 'BCK', LRCK: 'LRCK', SCKI: 'MCLK', DOUT: 'ADC_DATA_1', GPIO0: 'ADC_DATA_2' },
        ...{ GPIO1: 'SPARE_1', GPIO2: 'SPARE_2', GPIO3: null },
        ...{ SDA: 'SDA', SCL: 'SCL', AD: 'GND', MD0: 'GND' },
        ...{ AVDD: 'V3A', DVDD: 'V3D', IOVDD: 'V3D', AGND: 'GND', DGND: 'GND' },
        ...{ VREF: 'ADC_REF', LDO: 'ADC_LDO', MICBIAS: null, XI: 'GND', XO: null },
      },
      at: [0, 0],
    },
    C('C401', '1uF', ['GND', 'ADC_REF'], [-5.6, 2.4]),
    C('C402', '100nF', ['GND', 'V3A'], [-5.6, 0.65]),
    C('C403', '100nF', ['GND', 'ADC_LDO'], [-5.6, -1.1]),
    C('C404', '100nF', ['GND', 'V3D'], [-5.6, -2.85]),
    C('C405', '100nF', ['GND', 'V3D'], [-5.6, -4.6]),
    C('C406', '10uF', ['GND', 'V3A'], [-9.05, 1.4]),
    C('C407', '10uF', ['GND', 'ADC_LDO'], [-9.05, -0.85]),
    C('C408', '10uF', ['GND', 'V3D'], [-9.05, -3.1]),
    R('R401', TO_PI, ['ADC_DATA_1', 'DATA_IN_1'], [5.6, -2.6]),
    R('R402', TO_PI, ['ADC_DATA_2', 'DATA_IN_2'], [5.6, -0.6]),
    ...boardIn('10', ['MIC_N', 'ADC_MIC_N'], 0),
    ...boardIn('11', ['BUILT_IN', 'ADC_BUILT_IN'], 1),
    ...boardIn('12', ['MIC_P', 'ADC_MIC_P'], 2),
    ...boardIn('13', ['INSTRUMENT', 'ADC_INSTRUMENT'], 3),
    ...lineTap('14', ['LINE_L', 'NORMAL_L', 'ADC_NORMAL_L'], 4),
    ...lineTap('15', ['LINE_R', 'NORMAL_R', 'ADC_NORMAL_R'], 5),
    ...lineTap('16', ['LINE_L', 'LOUD_L', 'ADC_LOUD_L'], 6),
    ...lineTap('17', ['LINE_R', 'LOUD_R', 'ADC_LOUD_R'], 7),
    R('R418', LINE_IN.loud.shunt, ['LOUD_L', 'GND'], [10.3, ROWS[1], 90]),
    R('R419', LINE_IN.loud.shunt, ['LOUD_R', 'GND'], [12.2, ROWS[1], 90]),
    C('C418', '470pF', ['GND', 'LINE_L'], [columnAt(6), ROWS[2], 90]),
    C('C419', '470pF', ['GND', 'LINE_R'], [columnAt(7), ROWS[2], 90]),
  ],
);

/** An oscillator, in case the clock of the Pi is not good enough. The factory leaves all of it empty. */
export const SPARE_CLOCK: readonly Item[] = [
  {
    name: 'X1',
    part: OSCILLATOR,
    nets: { ENABLE: 'V3D', VDD: 'V3D', GND: 'GND', OUT: 'MCLK_SPARE' },
    at: [-15, 15.5] as const,
  },
  C('C110', '100nF', ['V3D', 'GND'], [-15, 18.3]),
  R('R110', LINE_OHM, ['MCLK_SPARE', 'MCLK'], [-15, 12.7]),
].map((item): Item => ({ ...item, isLeftOut: true }));
