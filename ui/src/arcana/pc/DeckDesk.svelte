<script lang="ts">
  import type { Snippet } from 'svelte';
  import { COMPARED } from '../../device/chosen';
  import { roomFor } from '../../device/decks';
  import { scaleFor } from '../../placing';
  import type { Session } from '../../session.svelte';
  import Button from '../../sparks/Button.svelte';
  import BankCard from '../../sigils/pc/BankCard.svelte';
  import TryBar from '../../sigils/pc/TryBar.svelte';
  import DeckCase from './DeckCase.svelte';

  type Props = {
    session: Session;
    footer: Snippet;
    /** Set while somebody tries layouts and sizes. It is called when that is done. */
    ontried?: (() => void) | undefined;
  };
  const { session, footer, ontried }: Props = $props();
  const { trying, ruler } = $derived(session);
  const { deck } = $derived(trying);

  /** Free room around the deck, in pixels. */
  const AROUND = 20;
  /** Pixels per millimetre. Any smaller, and a finger does not hit one key. */
  const LEAST = 2.05;

  let width = $state(0);
  let height = $state(0);
  let bar = $state(0);
  let isMeasuringAgain = $state(false);
  const isMeasuring = $derived(
    ontried && trying.isTrueSize && (isMeasuringAgain || ruler.scale === undefined),
  );
  let table = $state<HTMLElement>();

  const room = $derived({ width: width - AROUND, height: height - bar - AROUND });
  /** While they are compared, all sizes are drawn at one scale. */
  const fitting = $derived(scaleFor(ontried ? roomFor(COMPARED) : deck, room, LEAST));
  const scale = $derived((trying.isTrueSize ? ruler.scale : undefined) ?? fitting);
  /** In a narrow window half of it is seen at a time. */
  const isWider = $derived(width > 0 && deck.width * scale > width);
  const sides = $derived(
    deck.order[0] === 'screen' ? ['Screen', 'Pads and sliders'] : ['Pads and sliders', 'Screen'],
  );
  const goTo = (left: number) => {
    table?.scrollTo({ left, behavior: 'smooth' });
  };
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} />

<main>
  <h1 class="unseen">Synth Deck</h1>
  <div class="table" bind:this={table}>
    {#if isMeasuring}
      <BankCard
        {ruler}
        ondone={() => {
          isMeasuringAgain = false;
        }}
      />
    {:else}
      <DeckCase {session} {deck} {scale} />
    {/if}
  </div>
  <div class="bar" bind:clientHeight={bar}>
    {#if isWider}
      <div class="sides" role="group" aria-label="Side of the deck">
        <Button
          size="small"
          onclick={() => {
            goTo(0);
          }}>◀ {sides[0]}</Button
        >
        <Button
          size="small"
          onclick={() => {
            goTo(deck.width * scale);
          }}>{sides[1]} ▶</Button
        >
      </div>
    {/if}
    {#if ontried}
      <TryBar
        {trying}
        onmeasure={() => {
          isMeasuringAgain = true;
        }}
        ondone={ontried}
      />
    {:else}
      {@render footer()}
    {/if}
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
