<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { whereText } from '../../arranging';
  import StepRow from '../../glyphs/StepRow.svelte';
  import Where from '../../glyphs/Where.svelte';
  import type { Session } from '../../session.svelte';
  import LoopButton from '../../sigils/LoopButton.svelte';
  import StepExtras from '../../sigils/StepExtras.svelte';
  import StepLines from '../../sigils/StepLines.svelte';
  import StepNote from '../../sigils/StepNote.svelte';
  import StepTools from '../../sigils/StepTools.svelte';
  import Button from '../../sparks/Button.svelte';
  import ChoiceBox from '../../sparks/ChoiceBox.svelte';
  import Scroll from '../../sparks/Scroll.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { listing, tape } = $derived(session);
  const PANELS = {
    note: StepNote,
    extra: StepExtras,
    more: StepTools,
    lines: StepLines,
  } as const;
  const Panel = $derived(PANELS[listing.panel]);
  const isNote = $derived(listing.panel === 'note');

  let list = $state<HTMLElement>();
  /** A line can be gone after OK. The arrows then go on from the one that is chosen. */
  const goToLine = async () => {
    await tick();
    list?.querySelector<HTMLElement>('[data-chosen]')?.focus();
  };
  const pressLine = async () => {
    // With lines picked, OK is for going on, and never takes one of them away.
    if (listing.panel !== 'lines') await listing.toggle();
    await goToLine();
  };
  let shownPanel = untrack(() => listing.panel);
  /** The button that was pressed can be gone. The arrows then go on in the list too. */
  $effect(() => {
    if (listing.panel === shownPanel) return;
    shownPanel = listing.panel;
    if (document.activeElement === document.body) void goToLine();
  });
</script>

<div class="page">
  <Where
    news={session.news}
    path={['Build', whereText(tape.song), 'Notes']}
    next={listing.closed ? '' : listing.about}
  >
    {#snippet before()}<LoopButton looping={session.looping} />{/snippet}
    <div class="layer">
      <ChoiceBox
        label="What to show"
        choices={listing.choices}
        at={listing.chosen}
        onchange={(at) => {
          const choice = listing.choices[at];
          if (choice) listing.show(choice.shown);
        }}
      />
    </div>
    <Button onclick={listing.newLayer}>New layer</Button>
    <Button onclick={session.commands.build}>All parts</Button>
  </Where>
  {#if listing.closed}
    <p>{listing.closed}</p>
  {:else}
    <section>
      <div
        class="list"
        role="group"
        aria-label="Steps"
        bind:this={list}
        onpointerdown={listing.hold}
        onwheel={listing.hold}
      >
        <!-- Every line says these words itself to who can't see them. -->
        <div class="headings" aria-hidden="true">
          <small class="note">Note</small>
          {#if listing.hasLoudness}
            <small>Loud</small>
            <small>Long</small>
          {/if}
        </div>
        <Scroll>
          {#each listing.rows as row, at (`${String(row.step)}.${String(row.nth)}`)}
            {const isNow = $derived(listing.isNow(row))}
            <StepRow
              {row}
              {isNow}
              isChosen={at === listing.at}
              isPicked={listing.picking.has(row.step)}
              isFollowed={isNow && listing.isFollowing}
              onchoose={() => {
                listing.goTo(at);
              }}
              onok={pressLine}
            />
          {/each}
        </Scroll>
      </div>
      <div class="ways" role="group" aria-label="Go to another line">
        <Button
          aria-label="Bar before"
          note="bar"
          disabled={!listing.hasBars}
          onclick={() => {
            listing.goToBar(-1);
          }}>▲</Button
        >
        <Button
          aria-label="Line before"
          note="line"
          onclick={() => {
            listing.goTo(listing.at - 1);
          }}>▲</Button
        >
        <Button
          aria-label="Next line"
          note="line"
          onclick={() => {
            listing.goTo(listing.at + 1);
          }}>▼</Button
        >
        <Button
          aria-label="Next bar"
          note="bar"
          disabled={!listing.hasBars}
          onclick={() => {
            listing.goToBar(1);
          }}>▼</Button
        >
        <Button
          aria-label={isNote ? 'More' : 'Close'}
          note={isNote ? 'more' : 'close'}
          isOn={!isNote}
          onclick={listing.togglePanel}>{isNote ? '•••' : '✕'}</Button
        >
      </div>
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
    gap: 0.35em;
    min-height: 0;
  }
  .layer {
    max-width: 11.5em;
  }
  section {
    display: grid;
    grid-template-columns: minmax(0, 1.25fr) 2.9em minmax(0, 1fr);
    gap: 0.6em;
    min-height: 0;
  }
  .list {
    /* Not in rem: on the deck the browser of Linux does not make those larger with the rest. */
    --places: 2.9em 1.4em 2.6em 2em 2.4em minmax(0, 1fr);
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    min-height: 0;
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
    align-content: space-between;
  }
  p {
    align-self: center;
    margin: 0;
    padding: 0 1.5em;
    text-align: center;
  }
</style>
