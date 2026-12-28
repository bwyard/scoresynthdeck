import { untrack } from 'svelte';
import { chosenAt, listSlider, type Slider, SOUND } from './dials';
import { find } from './find';
import { inRange } from './notes';
import {
  allEntries,
  entriesIn,
  type Entry,
  entryAt,
  familiesOf,
  FIND,
  groupAt,
  groupNames,
  hiddenIn,
  isSame,
  MINE,
  OWN,
  type Place,
  RECENT,
  SAMPLES,
  type Shelf,
} from './ready';

/** What the list has to know about the rest. All but `choose` say how it is now. */
type Around = {
  readonly shelf: () => Shelf;
  readonly selected: () => number;
  /** Where the sound of the chosen part came from, and what it is called. */
  readonly place: () => Place | undefined;
  readonly name: () => string | undefined;
  readonly choose: (place: Place) => void;
};

const GROUP_KNOB = 0;
const SOUND_KNOB = 1;
/** Pad after pad gets something from these, so hitting the next one does not leave them. */
const STAYS: readonly string[] = [RECENT, SAMPLES, MINE];

/** The family that has to be open to see a sound. A starter always shows. */
const familyWith = (shelf: Shelf, place: Place | undefined) => {
  const entry = place && entryAt(shelf, place);
  return entry?.isStarter === false ? entry.family : undefined;
};

const textOf = (place: Place | undefined) =>
  place ? `${place.list} ${String(place.at)}` : 'nothing';

/** Looking through the groups and their sounds, by touch or with two knobs. */
export const createBrowsing = ({ shelf, selected, place, name, choose }: Around) => {
  const home = $derived.by(() => {
    const from = place();
    return from ? groupAt(shelf(), from) : OWN;
  });
  const chosen = $derived(`${String(selected())} ${textOf(place())}`);
  let stays: string | undefined;
  /** Follows the sound that is picked. In between, it stays where somebody looks. */
  let looked = $derived(chosen && untrack(() => stays ?? home));
  /** Follows the sound that is picked too, and in between it is the one that somebody opened. */
  let family = $derived(chosen && untrack(() => familyWith(shelf(), place())));
  let isFinding = $state(false);
  let text = $state('');

  const open = $derived(isFinding ? FIND : looked);
  const entries = $derived(
    isFinding ? find(allEntries(shelf()), text) : entriesIn(shelf(), looked, place()),
  );
  const openGroup = (group: string) => {
    isFinding = group === FIND;
    text = '';
    stays = STAYS.find((one) => one === group);
    if (isFinding) return;
    looked = group;
    family = group === home ? familyWith(shelf(), place()) : undefined;
  };

  /** The knob does not go to the page with letters by itself, but it does leave it. */
  const groups = $derived([...(isFinding ? [FIND] : []), ...groupNames(shelf())]);
  /** A knob goes past what can't be used. */
  const usable = $derived(entries.filter(({ problem }) => problem === undefined));
  const starters = $derived(entries.filter(({ isStarter }) => isStarter));
  const families = $derived(familiesOf(entries.filter(({ isStarter }) => isStarter === false)));
  const hidden = $derived(isFinding ? 0 : hiddenIn(shelf(), looked, place()));
  const at = $derived(usable.findIndex((entry) => isSame(entry.place, place())));
  const counts = $derived(
    groups.map((group) => (group === FIND ? undefined : entriesIn(shelf(), group, place()).length)),
  );
  /** A sound from another group comes first, so that the knob goes on from there. */
  const sounds = $derived<readonly (Entry | undefined)[]>(at < 0 ? [undefined, ...usable] : usable);
  const dials: readonly Slider[] = $derived.by(() => {
    const now = name() ?? '...';
    const names = sounds.map((entry) => entry?.name ?? now);
    return [
      { ...listSlider({ name: 'Group', knob: GROUP_KNOB }, groups, groups.indexOf(open)), counts },
      {
        ...listSlider({ name: SOUND, knob: SOUND_KNOB }, names, Math.max(at, 0)),
        text: now,
        isElsewhere: at < 0,
      },
    ];
  });

  const goTo = (knob: number, next: (dial: Slider) => number) => {
    const dial = dials.find((one) => one.knob === knob);
    if (!dial) return;
    const to = inRange(next(dial), 0, dial.choices.length - 1);
    if (to === chosenAt(dial.choices, dial.value)) return;
    if (knob === GROUP_KNOB) openGroup(groups[to] ?? OWN);
    const entry = sounds[to];
    if (knob === SOUND_KNOB && entry) choose(entry.place);
  };

  return {
    get home() {
      return home;
    },
    get open() {
      return open;
    },
    get entries() {
      return entries;
    },
    /** What shows at once in a group of ready-made sounds. */
    get starters() {
      return starters;
    },
    /** The rest of such a group. */
    get families() {
      return families;
    },
    /** The family that is open. */
    get family() {
      return family;
    },
    /** How many sounds of the open group are hidden, because their synth is off. */
    get hidden() {
      return hidden;
    },
    openFamily: (name: string) => {
      family = family === name ? undefined : name;
    },
    get text() {
      return text;
    },
    get dials() {
      return dials;
    },
    openGroup,
    find: (next: string) => {
      text = next;
    },
    /** Goes to the group of the sound that is chosen. */
    goHome: () => {
      openGroup(home);
    },
    /** Every click of a knob is one place further, up to the end. */
    turnBy: (knob: number, clicks: number) => {
      goTo(knob, ({ choices, value }) => chosenAt(choices, value) + clicks);
    },
    turnTo: (knob: number, value: number) => {
      goTo(knob, ({ choices }) => chosenAt(choices, value));
    },
  };
};
