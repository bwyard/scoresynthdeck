<script lang="ts">
  import type { Snippet } from 'svelte';
  import { CHOSEN_DECK } from '../../device/chosen';
  import { scaleFor } from '../../placing';
  import type { Session } from '../../session.svelte';
  import Button from '../../sparks/Button.svelte';
  import DeckCase from './DeckCase.svelte';

  type Props = { session: Session; footer: Snippet };
  const { session, footer }: Props = $props();

  /** Free room around the deck, in pixels. */
  const AROUND = 20;
  /** Pixels per millimetre. Any smaller, and a finger does not hit one key. */
  const LEAST = 2.05;

  let width = $state(0);
  let height = $state(0);
  let bar = $state(0);
  let table = $state<HTMLElement>();

  const room = $derived({ width: width - AROUND, height: height - bar - AROUND });
  const scale = $derived(scaleFor(CHOSEN_DECK, room, LEAST));
  /** In a narrow window half of it is seen at a time. */
  const isWider = $derived(width > 0 && CHOSEN_DECK.width * scale > width);
  const goTo = (left: number) => {
    table?.scrollTo({ left, behavior: 'smooth' });
  };
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} />

<main>
  <h1 class="unseen">Synth Deck</h1>
  <div class="table" bind:this={table}>
    <DeckCase {session} deck={CHOSEN_DECK} {scale} />
  </div>
  <div class="bar" bind:clientHeight={bar}>
    {#if isWider}
      <div class="sides" role="group" aria-label="Side of the deck">
        <Button
          size="small"
          onclick={() => {
            goTo(0);
          }}>◀ Screen</Button
        >
        <Button
          size="small"
          onclick={() => {
            goTo(CHOSEN_DECK.width * scale);
          }}>Pads and sliders ▶</Button
        >
      </div>
    {/if}
    {@render footer()}
  </div>
</main>

<style>
  main {
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto;
    grid-template-columns: minmax(0, 1fr);
    height: 100vh;
  }
  .table {
    display: flex;
    overflow: auto;
  }
  .bar {
    display: grid;
    gap: 0.5rem;
    padding: 2px 10px 8px;
  }
  .sides {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.5rem;
  }
</style>
