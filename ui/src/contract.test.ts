import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { deck, type Deck, type Listeners } from './deck';
import answers from './test/contract-answers.json';
import cases from './test/contract-cases.json';
import { createFakeDeck } from './test/fake-deck';

/**
 * The same cases go to the real deck, in `crates/deck-sim/src/contract.rs`. Its answers are kept in
 * `contract-answers.json`, and here the pretend one has to give the same.
 */
type Asked = readonly [command: string, details: object];
const isAsked = (value: unknown): value is Asked =>
  Array.isArray(value) && value.length === 2 && typeof value[0] === 'string';
const askedIn = (all: readonly unknown[]) => all.filter(isAsked);
const same = cases.same.map(({ name, does }) => ({ name, does: askedIn(does) }));
const wanted = new Map<string, readonly unknown[]>(Object.entries(answers));
const everythingAsked = [...same.flatMap(({ does }) => does), ...askedIn(cases.understood)];

/** What the window calls for every command, with the details in the same order. */
const CALLS = new Map<string, Exclude<keyof Deck, 'follow'>>([
  ['everything', 'everything'],
  ['keyboards', 'keyboards'],
  ['play', 'play'],
  ['keys_play', 'keysPlay'],
  ['knobs_turn', 'knobsTurn'],
  ['midi', 'midi'],
  ['learn', 'learn'],
  ['forget', 'forget'],
  ['reverse', 'turnRound'],
  ['bend', 'bend'],
  ['shared_beat', 'sharedBeat'],
  ['share_beat', 'shareBeat'],
  ['use_output', 'useOutput'],
  ['plays_whole', 'playsWhole'],
  ['play_once', 'playOnce'],
  ['repeat', 'repeat'],
  ['next_words', 'nextWords'],
  ['pull_recorded', 'pullRecorded'],
  ['click', 'click'],
  ['volume', 'volume'],
  ['edit', 'edit'],
  ['solo', 'solo'],
  ['hear', 'hear'],
  ['copy', 'copy'],
  ['paste', 'paste'],
  ['draw', 'draw'],
  ['undo', 'undo'],
  ['record', 'record'],
  ['pause', 'pause'],
  ['microphone', 'microphone'],
  ['gear', 'gear'],
  ['use_speaker', 'useSpeaker'],
  ['use_microphone', 'useMicrophone'],
  ['try_microphone', 'tryMicrophone'],
  ['run', 'run'],
  ['run_from', 'runFrom'],
  ['run_around', 'runAround'],
  ['play_only', 'playOnly'],
  ['stop', 'stop'],
  ['save', 'save'],
  ['export_sound', 'exportSound'],
  ['layers_apart', 'layersApart'],
  ['export_apart', 'exportApart'],
  ['stop_apart', 'stopApart'],
  ['keep_loop', 'keepLoop'],
  ['kept_loops', 'keptLoops'],
  ['put_loop', 'putLoop'],
  ['hear_loop', 'hearLoop'],
  ['throw_loop', 'throwLoop'],
  ['songs', 'songs'],
  ['synths_used', 'synthsUsed'],
  ['open', 'open'],
  ['begin', 'begin'],
  ['check_leaving', 'checkLeaving'],
  ['play_live', 'playLive'],
  ['end_live', 'endLive'],
  ['lock', 'lock'],
  ['next', 'next'],
  ['show', 'show'],
  ['arrange_show', 'arrangeShow'],
  ['begin_show', 'beginShow'],
  ['show_next', 'showNext'],
  ['next_song', 'nextSong'],
  ['changed_in_show', 'changedInShow'],
  ['end_show', 'endShow'],
  ['tap', 'tap'],
  ['push', 'pushSpeed'],
  ['panic', 'panic'],
  ['buttons_do', 'buttonsDo'],
  ['begins', 'begins'],
  ['folder', 'folder'],
  ['try_file', 'tryFile'],
  ['use_file', 'useFile'],
  ['record_sample', 'recordSample'],
  ['finish_sample', 'finishSample'],
  ['own', 'own'],
  ['use_sample', 'useSample'],
  ['name_sample', 'nameSample'],
  ['hide_sample', 'hideSample'],
  ['keep_settings', 'keepSettings'],
  ['outline', 'outline'],
  ['chop', 'hits'],
  ['dress', 'dress'],
  ['hear_as', 'hearAs'],
  ['kits', 'kits'],
  ['keep_kit', 'keepKit'],
  ['open_kit', 'openKit'],
  ['hide_kit', 'hideKit'],
  ['keep_sound', 'keepSound'],
  ['kept_sounds', 'keptSounds'],
  ['use_sound', 'useSound'],
  ['name_sound', 'nameSound'],
  ['throw_sound', 'throwSound'],
  ['note_clicks', 'noteClicks'],
  ['click_notes', 'clickNotes'],
  ['throw_click_notes', 'throwClickNotes'],
]);
const ask = (to: Deck, [command, details]: Asked): unknown =>
  Reflect.apply(to[CALLS.get(command) ?? 'stop'], to, Object.values(details));

/** Only the steps with a note in them, because there are 272. */
const stepsIn = (steps: unknown) =>
  (Array.isArray(steps) ? steps : []).flatMap((notes: unknown, part) =>
    (Array.isArray(notes) ? notes : []).flatMap((note: unknown, step) =>
      note === null ? [] : [`part ${String(part)} step ${String(step)}: ${JSON.stringify(note)}`],
    ),
  );
/** The pretend deck has a few sounds and jobs of its own, so those are not compared. */
const OWN = ['sounds', 'sound', 'knobs', 'groups', 'switches', 'rack', 'parts', 'jobs', 'device'];
const compared = (value: unknown): unknown =>
  JSON.parse(
    JSON.stringify(value ?? null, (name, inner: unknown) => {
      if (OWN.includes(name)) return undefined;
      if (name === 'steps') return stepsIn(inner);
      // Its sounds are its own, but there has to be one when the real deck says so.
      if (name === 'voice') return inner !== undefined;
      // The deck counts with fewer digits.
      return typeof inner === 'number' ? Number(inner.toFixed(5)) : inner;
    }),
  );

/** It has sounds of its own on its pads. What the mixer does to them has to be the same. */
const stripsOf = (parts: unknown) =>
  (Array.isArray(parts) ? parts : []).map((part: { strip?: unknown }) => compared(part.strip));
/** Only what the mixer does to it, when it is about a whole sound. */
const stripIn = (what: string, how: unknown) => {
  if (what === 'parts') return stripsOf(how);
  const { kind, to, ...rest } = (how ?? {}) as { readonly kind?: unknown; readonly to?: unknown };
  return what === 'live' && kind === 'part' ? { ...rest, kind, to: stripsOf([to]) } : how;
};
type Answer = { readonly told?: readonly (readonly [what: string, how: unknown])[] };
const withoutSounds = (answer: unknown) => {
  const { told = [], ...rest } = (answer ?? {}) as Answer;
  return {
    ...rest,
    told: told.map(([what, how]) => [what, stripIn(what, how)]),
  };
};

const answerOf = async (fake: Deck, asked: Asked) => {
  const tell = vi.fn<(what: string, how: unknown) => void>();
  const hear = (what: string) => (how: unknown) => {
    tell(what, compared(how));
  };
  const listeners: Listeners = {
    live: hear('live'),
    key: hear('key'),
    parts: hear('parts'),
    song: hear('song'),
    control: hear('control'),
    loop: hear('loop'),
    step: hear('step'),
    place: hear('place'),
    waiting: hear('waiting'),
    arrived: hear('arrived'),
    end: hear('end'),
    show: hear('show'),
    changed: hear('changed'),
    skipped: hear('skipped'),
    tapped: hear('tapped'),
    apart: hear('apart'),
    drawing: hear('drawing'),
    microphone: hear('microphone'),
    loudness: hear('loudness'),
    sampling: hear('sampling'),
    volume: hear('volume'),
    midi: hear('midi'),
    beat: hear('beat'),
    led: hear('led'),
    trouble: hear('trouble'),
    lost: hear('lost'),
    stopped: hear('stopped'),
    pen: hear('pen'),
  };
  const end = fake.follow(listeners);
  // The real deck fails with words, and not with an error.
  const failed = (problem: unknown) => ({
    answer: null,
    problem: problem instanceof Error ? problem.message : problem,
  });
  const answered = await Promise.resolve(ask(fake, asked)).then(
    (answer) => ({ answer: compared(answer) }),
    failed,
  );
  end();
  return { ...answered, told: tell.mock.calls };
};

afterEach(clearMocks);

describe('the pretend deck answers as the real one', () => {
  test.each(same)('$name', async ({ name, does }) => {
    expect(wanted.get(name)).toHaveLength(does.length);
    const fake = createFakeDeck({}, []);
    await does.reduce(async (before, asked, at) => {
      await before;
      const is = withoutSounds(await answerOf(fake, asked));
      expect([asked, is]).toEqual([asked, withoutSounds(wanted.get(name)?.[at])]);
    }, Promise.resolve());
  });
});

test('the window sends every command with the details that the real deck understands', () => {
  const send = vi.fn<(command: string, details: unknown) => void>();
  mockIPC(send);
  everythingAsked.forEach((asked) => void ask(deck, asked));
  const sent = send.mock.calls.map(([command, details]) => [command, details ?? {}]);
  expect(sent).toEqual(everythingAsked);
});

test('there is a case for everything that the window can ask', () => {
  const asked = new Set(everythingAsked.map(([command]) => CALLS.get(command)));
  expect(asked).toEqual(new Set(Object.keys(deck).filter((name) => name !== 'follow')));
});
