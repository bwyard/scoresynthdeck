<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { partText } from '../../arranging';
  import Namer from '../../glyphs/Namer.svelte';
  import StepRow from '../../glyphs/StepRow.svelte';
  import type { Session } from '../../session.svelte';
  import LineJumps from '../../sigils/LineJumps.svelte';
  import StepExtras from '../../sigils/StepExtras.svelte';
  import StepLines from '../../sigils/StepLines.svelte';
  import StepNote from '../../sigils/StepNote.svelte';
  import TopLine from '../../sigils/TopLine.svelte';
  import Scroll from '../../sparks/Scroll.svelte';

  type Props = { session: Session };
  /** Which note is here? */
  const { session }: Props = $props();
  const { calm, listing, more, tape } = $derived(session);
  const { names, at: shown, pick, name } = $derived(listing.list);
  /** Beside the lines. What is behind More has a box of its own. */
  const PANELS = { note: StepNote, extra: StepExtras, more: StepNote, lines: StepLines } as const;
  const Panel = $derived(PANELS[listing.panel]);
  const isLines = $derived(listing.panel === 'lines');
  const isAll = $derived(calm.has('every line'));
  const hint = $derived(calm.hint('notes', 'Touch a line to choose it'));

  let list = $state<HTMLElement>();
  /** A line can be gone after OK. The arrows then go on from the one that is chosen. */
  const goToLine = async () => {
    await tick();
    list?.querySelector<HTMLElement>('[data-chosen]')?.focus();
  };
  const pressLine = async () => {
    // With lines picked, OK is for going on, and never takes one of them away.
    if (!isLines) await listing.toggle();
    await goToLine();
  };
  let shownPanel = untrack(() => listing.panel);
  /** The button that was pressed can be gone. The arrows then go on in the list too. */
  $effect(() => {
    if (listing.panel === shownPanel) return;
    shownPanel = listing.panel;
    const isLost = document.activeElement === document.body;
    if (isLines || listing.panel === 'extra' || (isLost && !more.box)) void goToLine();
  });
</script>

<div class="page">
  <TopLine {session} {hint} about={listing.news} where={partText(tape.song)}>
    <Namer
      name={names[shown] ?? ''}
      before={{
        name: 'Layer before',
        isOff: shown <= 0,
        go: () => {
          pick(shown - 1);
        },
      }}
      after={{
        name: 'Layer after',
        isOff: shown === names.length - 1,
        go: () => {
          pick(shown + 1);
        },
      }}
      all={{
        name,
        go: () => {
          more.open('list');
        },
      }}
    />
  </TopLine>
  {#if listing.closed}
    <p>{listing.closed}</p>
  {:else}
    <section class={{ all: isAll }}>
      <div
        class="list"
        role="group"
        aria-label="Steps"
        bind:this={list}
        onpointerdown={listing.hold}
        onwheel={listing.hold}
      >
        {#if isAll}
          <!-- Every line says these words itself to who can't see them. -->
          <div class="headings" aria-hidden="true">
            <small class="note">Note</small>
            {#if listing.hasLoudness}
              <small>Loud</small>
              <small>Long</small>
            {/if}
          </div>
        {/if}
        <Scroll>
          {#each listing.rows as row, at (`${String(row.step)}.${String(row.nth)}`)}
            {const isNow = $derived(listing.isNow(row))}
            <StepRow
              {row}
              {isNow}
              isLarge={!isAll}
              isChosen={at === listing.at}
              isPicked={listing.picking.has(row.step)}
              isFollowed={isNow && listing.isFollowing}
              onchoose={() => {
                calm.use('notes');
                listing.goTo(at);
              }}
              onok={pressLine}
            />
          {/each}
        </Scroll>
      </div>
      {#if isAll}
        <div class="ways" role="group" aria-label="Go to another line">
          <LineJumps {listing} />
        </div>
      {/if}
      <div class="change" role="group" aria-label="Change it">
        <Panel {session} />
      </div>
    </section>
  {/if}
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    gap: var(--gap);
    min-height: 0;
  }
  section {
    display: grid;
    grid-template-columns: minmax(0, 1.25fr) minmax(0, 1fr);
    gap: 0.8em;
    min-height: 0;
  }
  .all {
    grid-template-columns: minmax(0, 1.25fr) 2.9em minmax(0, 1fr);
    gap: 0.6em;
  }
  .list {
    /* Not in rem: on the deck the browser of Linux does not make those larger with the rest. */
    --places: 3.4em 1.8em auto minmax(0, 1fr);
    display: grid;
    grid-template-rows: minmax(0, 1fr);
    min-height: 0;
  }
  .all > .list {
    --places: 2.9em 1.4em 2.6em 2em 2.4em minmax(0, 1fr);
    grid-template-rows: auto minmax(0, 1fr);
  }
  .headings {
    display: grid;
    grid-template-columns: var(--places);
    gap: 0.5em;
    height: 1.3em;
    padding: 0 0.4em;
    font-size: 1rem;
    line-height: 1.2;
    text-align: right;
    white-space: nowrap;
  }
  small {
    font-size: 0.75rem;
    opacity: 0.8;
  }
  .note {
    grid-column: 3;
    text-align: left;
  }
  .list > :global([data-scrolls]) {
    gap: 1px;
  }
  .ways {
    display: grid;
    align-content: space-between;
  }
  .change {
    display: grid;
    align-content: start;
    gap: 0.8em;
    min-height: 0;
  }
  .all > .change,
  .change:has(> :global(:nth-child(4))) {
    align-content: space-between;
    gap: 0;
  }
  p {
    align-self: center;
    margin: 0;
    padding: 0 1.5em;
    text-align: center;
  }
</style>
