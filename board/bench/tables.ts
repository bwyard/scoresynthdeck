import { results } from './results';

/** The tables of docs/audio-board-bench.md. */
const number = (value: number) =>
  Math.abs(value) >= 100 ? value.toFixed(0) : String(Number(value.toPrecision(3)));
const limit = (low?: number, high?: number) => {
  if (low !== undefined) return `${number(low)} or more`;
  return high === undefined ? 'to know' : `${number(high)} or less`;
};
export const benchTable = () => [
  '| Nr | What | Result | Limit |',
  '|---|---|---|---|',
  ...results().findings.map(
    ({ nr, what, value, unit, least, most }) =>
      `| ${String(nr)} | ${what} | ${number(value)} ${unit} | ${limit(least, most)} |`,
  ),
];
export const modelTable = () => [
  '| Part | What | Model | Accepted | Data sheet |',
  '|---|---|---|---|---|',
  ...results().checks.map(
    ({ part, what, value, unit, sheet, where }) =>
      `| ${part} | ${what} | ${number(value)} ${unit} | ${number(sheet.low)} to ${number(sheet.high)} | ${where} |`,
  ),
];
export const wayTable = () => [
  '| | Highest volt at XLR | How long | Relay is open after | 3.3 V of the converter then |',
  '|---|---|---|---|---|',
  ...results().ways.map(({ way, volt, lasts, until, supply }) => {
    const click =
      volt < 0.01 ? 'nothing | |' : `${volt.toFixed(1)} V | ${(lasts * 1e3).toFixed(1)} ms |`;
    return `| ${way} | ${click} ${(until * 1e3).toFixed(1)} ms | ${supply.toFixed(1)} V |`;
  }),
];
