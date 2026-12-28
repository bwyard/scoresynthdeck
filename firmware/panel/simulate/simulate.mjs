// Runs the real firmware on a simulated Pico, with pretend switches and knobs, and reads its USB MIDI.
import { readFileSync } from 'node:fs';
import { Simulator, GPIOPinState } from 'rp2040js';
import { bootromB1 } from './bootrom.ts';

const FLASH = 0x10000000;
const ROWS = [0, 1, 2, 3, 4, 5, 28];
const COLUMNS = [6, 7, 8, 9, 10, 11, 12, 13];
const KNOBS = [14, 16, 18, 20, 26];
const SET_ADDRESS = [0x00, 5, 1, 0, 0, 0, 0, 0];
const SET_CONFIGURATION = [0x00, 9, 1, 0, 0, 0, 0, 0];
const getConfiguration = (length) => [0x80, 6, 0, 2, 0, 0, length & 0xff, length >> 8];
const CONFIGURATION_LENGTH = 9;
const LIMIT = 60_000;

const simulator = new Simulator();
const pico = simulator.rp2040;
pico.loadBootrom(bootromB1);
pico.flash.set(readFileSync(process.argv[2]));
pico.core.PC = FLASH;

const seen = [];
let connected = false;
let total = null;
let about = [];
let midiEndpoint = -1;
const usb = pico.usbCtrl;
const setup = (packet) => usb.sendSetupPacket(new Uint8Array(packet));

const findMidi = (bytes) => {
  let midi = false;
  for (let at = 0; at < bytes.length; at += bytes[at]) {
    if (bytes[at + 1] === 4) midi = bytes[at + 5] === 1 && bytes[at + 6] === 3;
    if (midi && bytes[at + 1] === 5 && bytes[at + 2] & 0x80) return bytes[at + 2] & 0x0f;
  }
  throw new Error('the firmware has no MIDI output');
};
usb.onUSBEnabled = () => usb.resetDevice();
usb.onResetReceived = () => setup(SET_ADDRESS);
const hearMidi = (data) => {
  for (let at = 0; at < data.length; at += 4) seen.push([...data.slice(at + 1, at + 4)]);
};
const learnLength = (data) => {
  total = data[2] | (data[3] << 8);
  setup(getConfiguration(total));
};
const learnAbout = (data) => {
  about = [...about, ...data];
  if (about.length < total) return;
  midiEndpoint = findMidi(about);
  setup(SET_CONFIGURATION);
};
const acknowledged = () => {
  if (total === null) setup(getConfiguration(CONFIGURATION_LENGTH));
  else connected = true;
};
const hearSetup = (data) => {
  if (data.length === 0) acknowledged();
  else if (total === null) learnLength(data);
  else if (about.length < total) learnAbout(data);
};
usb.onEndpointWrite = (endpoint, data) => {
  if (endpoint === midiEndpoint) hearMidi(data);
  else if (endpoint === 0) hearSetup(data);
};

const down = new Set();
const isLow = (row) => pico.gpio[row].value === GPIOPinState.Low;
const wire = () =>
  COLUMNS.forEach((pin, column) => {
    const pulled = ROWS.some((row, at) => isLow(row) && down.has(at * COLUMNS.length + column));
    pico.gpio[pin].setInputValue(!pulled);
  });
let scans = 0;
ROWS.forEach((row) => pico.gpio[row].addListener(wire));
pico.gpio[0].addListener((state) => {
  if (state === GPIOPinState.Low) scans += 1;
});
KNOBS.flatMap((pin) => [pin, pin + 1]).forEach((pin) => pico.gpio[pin].setInputValue(true));
let lights = 0;
pico.gpio[22].addListener(() => (lights += 1));
wire();

const now = () => simulator.clock.nanos / 1e6;
const until = (ready, what) =>
  new Promise((done, fail) => {
    const began = Date.now();
    const look = () => {
      if (ready()) return done();
      if (Date.now() - began > LIMIT)
        return fail(new Error(`waited too long for ${what} (${now().toFixed(0)} ms simulated)`));
      setTimeout(look, 1);
    };
    look();
  });
const pass = (milliseconds) => {
  const end = now() + milliseconds;
  return until(() => now() >= end, `${milliseconds} ms`);
};
const messages = async (act, milliseconds = 30) => {
  seen.length = 0;
  act();
  await pass(milliseconds);
  return seen.map((message) => message.map((byte) => byte.toString(16).padStart(2, '0')).join(' '));
};
let failed = 0;
const check = (what, got, wanted) => {
  const good = JSON.stringify(got) === JSON.stringify(wanted);
  if (!good) failed += 1;
  console.log(
    `${good ? 'ok    ' : 'FAILED'} ${what}${good ? '' : `: got ${JSON.stringify(got)}, wanted ${JSON.stringify(wanted)}`}`,
  );
};
const hold =
  (...switches) =>
  () =>
    switches.forEach((at) => down.add(at));
const release =
  (...switches) =>
  () =>
    switches.forEach((at) => down.delete(at));

simulator.execute();
try {
  await until(() => connected, 'USB');
  await pass(80);
  console.log(`connected after ${now().toFixed(0)} ms simulated`);
  check('it ends old notes when it connects', seen.length, 2);
  check('first key down', await messages(hold(0)), ['90 30 64']);
  check('nothing more while it is held', await messages(hold()), []);
  check('first key up', await messages(release(0)), ['80 30 00']);
  check(
    'last key down and up',
    [...(await messages(hold(24))), ...(await messages(release(24)))],
    ['90 48 64', '80 48 00'],
  );
  check(
    'first pad',
    [...(await messages(hold(25))), ...(await messages(release(25)))],
    ['99 24 64', '89 24 00'],
  );
  check(
    'last pad',
    [...(await messages(hold(40))), ...(await messages(release(40)))],
    ['99 33 64', '89 33 00'],
  );
  check(
    'Play',
    [...(await messages(hold(41))), ...(await messages(release(41)))],
    ['b0 1e 7f', 'b0 1e 00'],
  );
  check(
    'Octave up',
    [...(await messages(hold(47))), ...(await messages(release(47)))],
    ['b0 32 3c'],
  );
  check(
    'OK',
    [...(await messages(hold(50))), ...(await messages(release(50)))],
    ['b0 27 7f', 'b0 27 00'],
  );
  check(
    'Down',
    [...(await messages(hold(52))), ...(await messages(release(52)))],
    ['b0 29 7f', 'b0 29 00'],
  );
  check('a chord of ten', (await messages(hold(0, 2, 4, 5, 7, 9, 11, 12, 14, 16))).length, 10);
  check('all let go', (await messages(release(0, 2, 4, 5, 7, 9, 11, 12, 14, 16))).length, 10);
  for (const [knob, pin] of KNOBS.entries()) {
    const turned = [];
    for (const [a, b] of [
      [1, 0],
      [0, 0],
      [0, 1],
      [1, 1],
    ]) {
      turned.push(
        ...(await messages(() => {
          pico.gpio[pin].setInputValue(a === 1);
          pico.gpio[pin + 1].setInputValue(b === 1);
        }, 5)),
      );
    }
    check(`knob ${knob + 1} to the right`, turned, [`b0 ${(20 + knob).toString(16)} 41`]);
  }
  const before = scans;
  await pass(200);
  console.log(`${((scans - before) * 5).toFixed(0)} scans per second, wanted 1000`);
  check('the pad lights get data', lights > 0, true);
} catch (error) {
  failed += 1;
  console.log(
    `FAILED ${error.message}; scans ${scans}, lights ${lights}, program at 0x${pico.core.PC.toString(16)}`,
  );
}
simulator.stop();
process.exit(failed ? 1 : 0);
