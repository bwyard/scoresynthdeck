<script lang="ts">
  import { COMMANDS } from '../../commands';
  import { knobNames } from '../../device/knob-names';
  import { KNOBS } from '../../device/measurements';
  import KnobNames from '../../glyphs/KnobNames.svelte';
  import type { Session } from '../../session.svelte';
  import ListSheet from '../../sigils/ListSheet.svelte';
  import LoopSheet from '../../sigils/LoopSheet.svelte';
  import NameSheet from '../../sigils/NameSheet.svelte';
  import Button from '../../sparks/Button.svelte';
  import { jump, keepPlace, openTab, stayAt, steer } from '../../steer';
  import { MORE, type Page, PAGES, tabOf, TABS } from './pages';

  type Props = {
    session: Session;
    /** How wide and how high it is drawn, before it is made larger. */
    width: number;
    height: number;
    beat?: Page;
    knobCount?: number;
    /** How many places are free before the first of them. */
    knobsFrom?: number;
  };
  const {
    session,
    width,
    height,
    beat = PAGES.beat,
    knobCount = KNOBS.length,
    knobsFrom = 0,
  }: Props = $props();

  const HEIGHT_OF_8_INCH = 480;

  const Content = $derived(session.side === 'beat' ? beat : PAGES[session.side]);
  const Over = $derived.by(() => {
    if (session.looping.isOpen) return LoopSheet;
    if (session.more.box === 'list') return ListSheet;
    if (session.more.box === 'name') return NameSheet;
    return session.more.box === 'more' ? MORE[session.side] : undefined;
  });
  const tab = $derived(tabOf(session.side));
  const knobs = $derived(knobNames(session.dials, { count: knobCount, from: knobsFrom }));
</script>

<section
  class={['device', { roomy: height >= HEIGHT_OF_8_INCH }]}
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
    {#each TABS as { side, command } (side)}
      <Button
        isOn={tab === side}
        aria-current={tab === side ? 'page' : undefined}
        onclick={() => session.commands[command]()}
        {@attach tab === side && openTab}>{COMMANDS[command]}</Button
      >
    {/each}
  </nav>
  <div class="page" inert={Over !== undefined}><Content {session} /></div>
  {#if Over}<div class="sheet"><Over {session} /></div>{/if}
  {#if session.clicks.isOn}<i class="noting" role="note" aria-label="Click notes are on"></i>{/if}
  <KnobNames {knobs} isNoting={session.clicks.isOn} hasFrame={session.side === 'grid'} />
</section>

<style>
  section {
    position: relative;
    zoom: var(--zoom);
    box-sizing: border-box;
    padding: 0.5rem 0 0.4rem;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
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
  /* Before the first arrow, the frame is at the page that is open. */
  section:not(:has(:focus)) :global([data-at]),
  section:not(:has(:focus, [data-at])) nav > :global([aria-current]),
  section:not(:has(:focus, [data-at])) nav:not(:has([aria-current])) > :global(:first-child) {
    outline: 3px solid var(--frame, #fff);
    outline-offset: 1px;
  }
  section :global(:is(button, input, select)) {
    min-height: 44px;
  }
  section :global([aria-label='Letters'] button) {
    min-height: 42px;
  }
  nav {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 0.4rem;
  }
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
</style>
