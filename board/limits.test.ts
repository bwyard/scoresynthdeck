import { expect, test } from 'vitest';
import * as limits from './limits';

const { LINE_IN, dBu } = limits;

test('XLR gives +14 dBu or more to a mixer', () => {
  expect(dBu(limits.outputVrms(2, 10_000))).toBeGreaterThan(14);
});

test('a cable to RCA that grounds one contact gives about 2 V and clips nothing', () => {
  expect(limits.outputVrms(1, 10_000)).toBeCloseTo(2.05, 2);
  expect(limits.groundedPeakAmp).toBeLessThan(limits.SINK_LIMIT_AMP);
  expect(limits.headroom(limits.groundedPeakAmp)).toBeGreaterThan(0.3);
});

test('48 V from a mixer leaves room for the sound, and stays below what the clamp diodes take', () => {
  expect(limits.headroom(limits.phantomAmp)).toBeGreaterThan(0.3);
  expect(limits.surgeAmp).toBeLessThan(0.6);
});

test('Line in takes +24 dBu, and a quiet source is still far above the noise', () => {
  expect(dBu(limits.lineMaxVrms(LINE_IN.loud))).toBeGreaterThan(24);
  expect(dBu(limits.lineMaxVrms(LINE_IN.normal))).toBeGreaterThan(14);
  expect(limits.lineAboveNoise(LINE_IN.normal, 0.316)).toBeGreaterThan(80);
  expect(limits.lineInOhm).toBeGreaterThan(7_000);
  expect(limits.clampAmp).toBeLessThan(limits.ADC_CLAMP_AMP);
});
