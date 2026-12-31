<script lang="ts">
  import { partText } from '../../arranging';
  import Namer from '../../glyphs/Namer.svelte';
  import type { Session } from '../../session.svelte';
  import LineJumps from '../../sigils/LineJumps.svelte';
  import StepExtras from '../../sigils/StepExtras.svelte';
  import StepLines from '../../sigils/StepLines.svelte';
  import StepList from '../../sigils/StepList.svelte';
  import StepNote from '../../sigils/StepNote.svelte';
  import TopLine from '../../sigils/TopLine.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { calm, listing, more, tape } = $derived(session);
  const { names, at: shown, pick, name } = $derived(listing.list);
  const PANELS = { note: StepNote, extra: StepExtras, more: StepNote, lines: StepLines } as const;
  const Panel = $derived(PANELS[listing.panel]);
  const isAll = $derived(calm.has('every line'));
  const hint = $derived(calm.hint('notes', 'Touch a line to choose it'));
</script>

<div class="page">
  <TopLine {session} {hint} about={listing.news} where={partText(tape.song)}>
    <Namer
      isTight={session.grid.isFrom}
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
      <StepList {session} />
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
