<script lang="ts">
  import { KNOBS, PICTURE_BOX } from '../../device/measurements';
  import type { Session, Side } from '../../session.svelte';
  import BeatMore from '../../sigils/BeatMore.svelte';
  import BuildMore from '../../sigils/BuildMore.svelte';
  import ClickSettings from '../../sigils/ClickSettings.svelte';
  import ButtonSettings from '../../sigils/ButtonSettings.svelte';
  import GearSettings from '../../sigils/GearSettings.svelte';
  import GridMore from '../../sigils/GridMore.svelte';
  import LooksSettings from '../../sigils/LooksSettings.svelte';
  import LicenceSettings from '../../sigils/LicenceSettings.svelte';
  import LiveSettings from '../../sigils/LiveSettings.svelte';
  import MidiSettings from '../../sigils/MidiSettings.svelte';
  import NewsSettings from '../../sigils/NewsSettings.svelte';
  import PadSettings from '../../sigils/PadSettings.svelte';
  import ShowSettings from '../../sigils/ShowSettings.svelte';
  import ShowsSettings from '../../sigils/ShowsSettings.svelte';
  import TappingSettings from '../../sigils/TappingSettings.svelte';
  import type { Command } from '../../commands';
  import DeckApart from './DeckApart.svelte';
  import DeckEasy from './DeckEasy.svelte';
  import DeckGrid from './DeckGrid.svelte';
  import DeckGroups from './DeckGroups.svelte';
  import DeckHelp from './DeckHelp.svelte';
  import DeckLayers from './DeckLayers.svelte';
  import DeckSlowMove from './DeckSlowMove.svelte';
  import DeckLoops from './DeckLoops.svelte';
  import DeckBeat from './DeckBeat.svelte';
  import DeckBuild from './DeckBuild.svelte';
  import DeckMixer from './DeckMixer.svelte';
  import DeckMain from './DeckMain.svelte';
  import DeckPull from './DeckPull.svelte';
  import DeckSettings from './DeckSettings.svelte';
  import DeckSongs from './DeckSongs.svelte';
  import DeckSteps from './DeckSteps.svelte';
  import DeckTheremin from './DeckTheremin.svelte';
  import ListSheet from '../../sigils/ListSheet.svelte';
  import NameSheet from '../../sigils/NameSheet.svelte';
  import NotesMore from '../../sigils/NotesMore.svelte';
  import LoopSheet from '../../sigils/LoopSheet.svelte';
  import Sounds from '../../sigils/Sounds.svelte';
  import ChopPage from '../../sigils/ChopPage.svelte';
  import KitsPage from '../../sigils/KitsPage.svelte';
  import RecordPage from '../../sigils/RecordPage.svelte';
  import SampleFiles from '../../sigils/SampleFiles.svelte';
  import SamplePage from '../../sigils/SamplePage.svelte';
  import StopsPage from '../../sigils/StopsPage.svelte';
  import { SAMPLE_PAGES } from '../../samples';
  import { jump, keepPlace, openTab, stayAt, steer } from '../../steer';
  import { COMMANDS } from '../../commands';
  import { dialsOf } from '../../dials';

  import Button from '../../sparks/Button.svelte';

  type Props = {
    session: Session;
    /** How wide and how high it is drawn, before it is made larger. */
    width: number;
    height: number;
    /** Another page for the steps of one sound, where there is room for more. */
    beat?: typeof DeckBeat;
    /** How many knobs are under it. */
    knobCount?: number;
    /** How many places are free before the first of them. */
    knobsFrom?: number;
  };
  const {
    session,
    width,
    height,
    beat = DeckBeat,
    knobCount = KNOBS.length,
    knobsFrom = 0,
  }: Props = $props();

  /** As high as the 8 inch screen. Pages with a sample on them use it for larger buttons. */
  const ROOMY = 480;

  type View = { side: Side; command: Command; content: typeof DeckMain };
  const VIEWS: readonly View[] = $derived([
    { side: 'pads', command: 'back', content: DeckMain },
    { side: 'grid', command: 'beat', content: DeckGrid },
    { side: 'sounds', command: 'sounds', content: Sounds },
    { side: 'songs', command: 'songs', content: DeckSongs },
    { side: 'build', command: 'build', content: DeckBuild },
    { side: 'settings', command: 'settings', content: DeckSettings },
    { side: 'help', command: 'help', content: DeckHelp },
  ]);
  /** The theremin, the groups and the mixer are opened on Main and the others in Settings, so they have no button at the top. */
  const INNER: Partial<Record<Side, typeof DeckMain>> = $derived({
    beat,
    theremin: DeckTheremin,
    steps: DeckSteps,
    layers: DeckLayers,
    sweep: DeckSlowMove,
    loops: DeckLoops,
    pull: DeckPull,
    apart: DeckApart,
    easy: DeckEasy,
    groups: DeckGroups,
    mixer: DeckMixer,
    gear: GearSettings,
    looks: LooksSettings,
    pad: PadSettings,
    buttons: ButtonSettings,
    news: NewsSettings,
    licences: LicenceSettings,
    midi: MidiSettings,
    live: LiveSettings,
    show: ShowSettings,
    tapping: TappingSettings,
    shows: ShowsSettings,
    clicks: ClickSettings,
    files: SampleFiles,
    record: RecordPage,
    sample: SamplePage,
    stops: StopsPage,
    kits: KitsPage,
    chop: ChopPage,
  });
  const Content = $derived(
    INNER[session.side] ?? VIEWS.find(({ side }) => side === session.side)?.content ?? DeckMain,
  );

  const MORE: Partial<Record<Side, typeof DeckMain>> = {
    grid: GridMore,
    beat: BeatMore,
    build: BuildMore,
    steps: NotesMore,
  };
  /** What is open over the page. */
  const Over = $derived.by(() => {
    if (session.looping.isOpen) return LoopSheet;
    if (session.more.box === 'list') return ListSheet;
    if (session.more.box === 'name') return NameSheet;
    return session.more.box === 'more' ? MORE[session.side] : undefined;
  });

  /** Everything inside a part is further than Build. */
  const isInBuild = $derived(['steps', 'layers', 'sweep', 'loops', 'pull'].includes(session.side));
  const top = $derived.by(() => {
    if (SAMPLE_PAGES.includes(session.side)) return 'sounds';
    if (session.side === 'apart') return 'songs';
    if (session.side === 'beat') return 'grid';
    return isInBuild ? 'build' : session.side;
  });

  /** Halfway between two knobs, a place on the screen goes from the one to the other. */
  const middles = KNOBS.map(({ x, width }) => (x + width / 2 - PICTURE_BOX.x) / PICTURE_BOX.width);
  const edges = [0, ...middles.slice(1).map((middle, at) => (middle + (middles[at] ?? 0)) / 2), 1];
  /** What every real knob does now, right above it. One that does nothing leaves its room to the others. */
  const dials = $derived(dialsOf(session.dials, knobCount));
  const knobs = $derived(
    KNOBS.map(({ name }, at) => ({
      name,
      share: ((edges[at + 1] ?? 1) - (edges[at] ?? 0)) * 100,
      dial: dials[at - knobsFrom],
    })),
  );
  /** Beside the names of the other knobs is room to say that click notes are on. A row without names stays empty. */
  const free = $derived(
    session.clicks.isOn && knobs.some(({ dial }) => dial)
      ? knobs.findLast(({ dial }) => !dial)?.name
      : undefined,
  );
</script>

<section
  class={['device', { roomy: height >= ROOMY }]}
  aria-label="Screen"
  data-page={session.side}
  style:width="{width}px"
  style:height="{height}px"
  onfocusin={({ currentTarget, target }) => {
    stayAt(currentTarget, target);
  }}
  {@attach keepPlace}
  {@attach (screen) =>
    session.steerWith({
      step: (arrow) => {
        steer(screen, arrow);
      },
      jump: (arrow) => jump(screen, arrow),
    })}
>
  <nav aria-label="Top bar">
    {#each VIEWS as { side, command } (side)}
      <Button
        isOn={top === side}
        aria-current={top === side ? 'page' : undefined}
        onclick={() => session.commands[command]()}
        {@attach top === side && openTab}>{COMMANDS[command]}</Button
      >
    {/each}
  </nav>
  <div class="page" inert={Over !== undefined}><Content {session} /></div>
  {#if Over}<div class="sheet"><Over {session} /></div>{/if}
  {#if session.clicks.isOn}<i class="noting" role="note" aria-label="Click notes are on"></i>{/if}
  <div class={{ knobs: true, framed: session.side === 'grid' }}>
    {#each knobs as { name, share, dial } (name)}
      <span class={{ free: name === free }} style:flex-basis="{share}%"
        >{#if dial}{dial.isPlainAlone ? '' : dial.name}
          <b>{dial.text}</b>{:else if name === free}<small aria-hidden="true">Click notes on</small
          >{/if}</span
      >
    {/each}
  </div>
</section>

<style>
  section {
    position: relative;
    zoom: var(--zoom);
    box-sizing: border-box;
    padding: 0.5rem 0 0.4rem;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    /* A long name in the last row never makes the screen wider. */
    grid-template-columns: minmax(0, 1fr);
    gap: 0.65rem;
    font-size: 1rem;
    background: var(--ground);
    --gap: 0.35em;
    --touch: 44px;
    --big: 3em;
    --time: 1.4em;
  }
  .roomy {
    --gap: 0.6em;
    --touch: 52px;
    --big: 4.5em;
    --time: 2em;
  }
  nav,
  .page > :global(*) {
    margin: 0 0.75rem;
  }
  .page {
    display: contents;
  }
  /* Right under the button it belongs to. */
  .sheet {
    position: absolute;
    inset: calc(1.7rem + 44px + var(--touch)) 0.75rem 2.4rem;
    z-index: 1;
    display: grid;
    align-items: start;
  }
  .page[inert] > :global(*) {
    opacity: 0.6;
  }
  section :global(:focus) {
    outline: 3px solid #fff;
    outline-offset: 1px;
  }
  /* Where the arrows go on from. Before the first press that is the page that is open. */
  section:not(:has(:focus)) :global([data-at]),
  section:not(:has(:focus, [data-at])) nav > :global([aria-current]),
  section:not(:has(:focus, [data-at])) nav:not(:has([aria-current])) > :global(:first-child) {
    outline: 3px solid var(--frame, #fff);
    outline-offset: 1px;
  }
  /* Large enough for a finger. */
  section :global(:is(button, input, select)) {
    min-height: 44px;
  }
  /* 26 letters do not fit at that size. */
  section :global([aria-label='Letters'] button) {
    min-height: 42px;
  }
  nav {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 0.4rem;
  }
  .knobs {
    display: flex;
    gap: 0.7rem;
    padding: 0 0.75rem;
    white-space: nowrap;
    text-align: center;
  }
  /* They belong to the row that has the same frame. */
  .framed {
    margin: 0 0.75rem;
    padding: 0.2rem 0.6rem;
    border: 2px solid var(--accent);
    border-radius: 8px;
  }
  .knobs span {
    flex-shrink: 9;
  }
  .knobs span:has(b) {
    flex-shrink: 1;
    min-width: max-content;
  }
  .knobs span:first-child {
    text-align: left;
  }
  /* In the edge above the buttons, where nothing else is. */
  section > .noting {
    position: absolute;
    top: 0;
    right: 0;
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 50%;
    background: var(--accent);
    pointer-events: none;
  }
  /* It takes no room from the names of the knobs, and is only there when it fits. */
  .knobs .free {
    container-type: inline-size;
    text-align: right;
  }
  small {
    display: none;
    font-size: 0.875rem;
    color: var(--accent);
  }
  @container (min-width: 6.5rem) {
    small {
      display: inline;
    }
  }
  b {
    color: var(--accent);
  }
</style>
