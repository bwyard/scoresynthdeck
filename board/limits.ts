/**
 * The numbers behind docs/audio-board.md, so that a changed value shows at once which requirement it breaks.
 * Sources: PCM5242 (TI SLASE12A), PCM1865 (TI SLAS831D), OPA1679 (TI SBOS855E), LM27762 (TI SNVSAF7C).
 */

/** What one contact of the converter gives at its loudest. PCM5242, "Single Ended Output voltage". */
export const DAC_LEG_VRMS = 2.1;
/** What one input contact takes. PCM1865, "Full-scale voltage input", single-ended. */
export const ADC_PIN_VRMS = 2.1;
/** PCM1865, "Input impedance per analog input pin". The PCM1863 has 20 000. */
const ADC_PIN_OHM = 10_000;
/** PCM1865, single-ended input, 0 dB gain. */
const ADC_NOISE_DB = 106;
/** ESD diodes of the PCM1865, "~5 mA treated as an absolute maximum". */
export const ADC_CLAMP_AMP = 0.005;

/** First the 50 ohm TI asks for against long cables, then the clamp diodes, then the rest up to the socket. */
export const OUT = { inner: 49.9, outer: 200 } as const;
/**
 * Two resistors in front of each output amplifier with a capacitor in the middle, and a resistor and capacitor across
 * it. That takes away what the converter makes above the sound. The two in front add up to `feedback`, or nearly, so
 * the level stays.
 */
export const FILTER = {
  series: 2_490,
  middle: '1000pF',
  feedback: 4_990,
  across: '330pF',
} as const;
/** Worst after soldering. Bourns MF-NSMF075/8X, "R1max". */
const FUSE_OHM = 0.35;
/** What the board takes from 5 V, an estimate. */
export const BOARD_AMP = 0.33;
/** The fuse still lets this through at 60 °C. */
export const FUSE_HOLD_AMP = 0.52;
/** What the LM27762 loses below zero with about 40 mA. Read by eye from figures 5-3 and 5-4, 25 °C. */
const PUMP_LOSS_VOLT = 0.215;
/** Upper and lower resistor of the LM27762. The lower ones have to be 50 000 ohm or more. */
export const RAIL = { plus: 274_000, minus: 267_000, lower: 100_000 } as const;
/**
 * How far below its supply the OPA1679 stops, per ampere it sinks. Read by eye from figure 6-23 at 25 °C: about 1.8 V
 * at 20 mA. That figure is for 18 V supplies, so the real board has to confirm it.
 */
const SINK_OHM = 95;
/** The same figure at 85 °C: above this the output gives up. */
export const SINK_LIMIT_AMP = 0.024;

/** `loud` is for a DJ system, `normal` for a phone or a synth. Both are wired, the program picks one. */
export const LINE_IN = {
  loud: { series: 10_000, shunt: 2_400 },
  normal: { series: 10_000, shunt: Infinity },
} as const;
type Tap = Readonly<Record<'series' | 'shunt', number>>;

const peak = (vrms: number) => vrms * Math.SQRT2;
const dB = (ratio: number) => 20 * Math.log10(ratio);
/** 0 dBu is 0.775 V. */
export const dBu = (vrms: number) => dB(vrms / Math.sqrt(0.6));
const parallel = (a: number, b: number) => 1 / (1 / a + 1 / b);

export const rails = {
  plus: 1.2 * (1 + RAIL.plus / RAIL.lower),
  minus: 1.22 * (1 + RAIL.minus / RAIL.lower),
};
const legOhm = OUT.inner + OUT.outer;
/** At the end of the cable. `legs` is 1 when the cable joins the other one to ground. */
export const outputVrms = (legs: 1 | 2, loadOhm: number) =>
  (legs * DAC_LEG_VRMS * loadOhm) / (loadOhm + legs * legOhm);
/** What a grounded contact asks of its amplifier, at the loudest. */
export const groundedPeakAmp = peak(DAC_LEG_VRMS) / legOhm;
/** The supply below zero, with this much at the 5 V plug. When 5 V gets low, it gets lower too. */
export const minusRailAt = (plugVolt: number) =>
  Math.min(rails.minus, plugVolt - BOARD_AMP * FUSE_OHM - PUMP_LOSS_VOLT);
/** Volts left before that amplifier clips. Below zero it does. */
export const headroom = (amp: number, plugVolt = 5) =>
  Math.min(rails.plus, minusRailAt(plugVolt)) - amp * SINK_OHM - peak(DAC_LEG_VRMS);
const lossOfPole = (hertz: number, ohm: number, picofarad: string) =>
  dB(Math.hypot(1, 2 * Math.PI * hertz * ohm * Number.parseFloat(picofarad) * 1e-12));
/** How much quieter the output is at this pitch, in dB. */
export const filterLoss = (hertz: number) =>
  lossOfPole(hertz, FILTER.series / 2, FILTER.middle) +
  lossOfPole(hertz, FILTER.feedback, FILTER.across);
/** A mixer sends 48 V through 6810 ohm into each contact, also when it is switched on by mistake. */
export const phantomAmp = 48 / (6_810 + legOhm);
/** For a moment, when a charged cable is plugged in. */
export const surgeAmp = 48 / OUT.outer;

const tapGain = ({ series, shunt }: Tap) => {
  const lower = parallel(shunt, ADC_PIN_OHM);
  return lower / (lower + series);
};
export const lineMaxVrms = (tap: Tap) => ADC_PIN_VRMS / tapGain(tap);
/** How far the hiss is below a source of this level. */
export const lineAboveNoise = (tap: Tap, vrms: number) =>
  ADC_NOISE_DB + dB((vrms * tapGain(tap)) / ADC_PIN_VRMS);
export const lineInOhm =
  1 /
  Object.values(LINE_IN).reduce(
    (sum, { series, shunt }) => sum + 1 / (series + parallel(shunt, ADC_PIN_OHM)),
    0,
  );
/** Worst case: `normal` is fed the loudest signal that `loud` takes. */
export const clampAmp = peak(lineMaxVrms(LINE_IN.loud)) / LINE_IN.normal.series;
