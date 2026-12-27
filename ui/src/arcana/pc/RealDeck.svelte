<script lang="ts">
  import { COMPARED } from '../../device/chosen';
  import { PLANNED_AT, roomFor } from '../../device/decks';
  import { scaleFor } from '../../placing';
  import type { Session } from '../../session.svelte';
  import BankCard from '../../sigils/pc/BankCard.svelte';
  import DeckSizes from '../../sigils/pc/DeckSizes.svelte';
  import DeckCase from './DeckCase.svelte';

  type Props = { session: Session; onback: () => void };
  const { session, onback }: Props = $props();
  const { ruler } = $derived(session);

  /** Free room around the deck, in pixels. */
  const AROUND = 32;

  let at = $state(PLANNED_AT);
  let isTrueSize = $state(false);
  let isMeasuring = $state(false);
  let width = $state(0);
  let height = $state(0);
  let bar = $state(0);

  /** Small enough for the largest deck, so that all of them are drawn at one scale. */
  const fitting = $derived(
    scaleFor(roomFor(COMPARED), { width: width - AROUND, height: height - bar - AROUND }),
  );
  const scale = $derived((isTrueSize ? ruler.scale : undefined) ?? fitting);

  const measure = () => {
    isMeasuring = true;
  };
  const toggleTrueSize = () => {
    isTrueSize = !isTrueSize;
    isMeasuring = isTrueSize && ruler.scale === undefined;
  };
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} />

<main>
  <h1 class="unseen">The real deck</h1>
  <div bind:clientHeight={bar}>
    <DeckSizes
      decks={COMPARED}
      {at}
      {isTrueSize}
      onpick={(next) => {
        at = next;
      }}
      ontruesize={toggleTrueSize}
      onmeasure={measure}
      {onback}
    />
  </div>
  {#if isMeasuring}
    <BankCard
      {ruler}
      ondone={() => {
        isMeasuring = false;
      }}
    />
  {:else}
    <!-- A deck of its true size can be larger than the window. -->
    <div class="table" style:max-height="{height - bar}px">
      {#each COMPARED.slice(at, at + 1) as deck (deck.panel.inches)}
        <DeckCase {session} {deck} {scale} />
      {/each}
    </div>
  {/if}
</main>

<style>
  .table {
    display: flex;
    box-sizing: border-box;
    padding: 1rem;
    overflow: auto;
  }
</style>
