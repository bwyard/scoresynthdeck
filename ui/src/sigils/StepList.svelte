<script lang="ts">
  import { tick, untrack } from 'svelte';
  import StepRow from '../glyphs/StepRow.svelte';
  import type { Session } from '../session.svelte';
  import Scroll from '../sparks/Scroll.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { calm, listing, more } = $derived(session);
  const isLines = $derived(listing.panel === 'lines');
  const isAll = $derived(calm.has('every line'));

  let list = $state<HTMLElement>();
  const goToLine = async () => {
    await tick();
    list?.querySelector<HTMLElement>('[data-chosen]')?.focus();
  };
  const pressLine = async () => {
    // With lines picked, OK is for going on, and never takes one of them away.
    if (!isLines) await listing.toggle();
    await goToLine();
  };
  let panelBefore = untrack(() => listing.panel);
  $effect(() => {
    if (listing.panel === panelBefore) return;
    panelBefore = listing.panel;
    const isPressedGone = document.activeElement === document.body;
    if (isLines || listing.panel === 'extra' || (isPressedGone && !more.box)) void goToLine();
  });
</script>

<div
  class={['list', { all: isAll }]}
  role="group"
  aria-label="Steps"
  bind:this={list}
  onpointerdown={listing.hold}
  onwheel={listing.hold}
>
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

<style>
  .list {
    /* Not in rem: on the deck the browser of Linux does not make those larger with the rest. */
    --places: 2.9em 1.6em 3em 2.2em 2.6em minmax(0, 1fr);
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    min-height: 0;
  }
  .all {
    --places: 2.9em 1.4em 2.6em 2em 2.4em minmax(0, 1fr);
  }
  .list > :global([data-scrolls]) {
    gap: 1px;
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
</style>
