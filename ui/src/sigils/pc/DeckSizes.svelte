<script lang="ts">
  import type { DeckSize } from '../../device/decks';
  import Button from '../../sparks/Button.svelte';

  type Props = {
    decks: readonly DeckSize[];
    at: number;
    isTrueSize: boolean;
    onpick: (at: number) => void;
    ontruesize: () => void;
    onmeasure: () => void;
    onback: () => void;
  };
  const { decks, at, isTrueSize, onpick, ontruesize, onmeasure, onback }: Props = $props();

  const centimetres = (millimetres: number) => String(Math.round(millimetres) / 10);
  const about = $derived(
    decks.slice(at, at + 1).map(({ width, height, panel, hasBars }) => ({
      case: `The case is ${centimetres(width)} by ${centimetres(height)} cm.`,
      more:
        panel.inches === decks[0]?.panel.inches
          ? 'Everything is in its place.'
          : 'Keys, pads, knobs and buttons are as large as before. The knobs stand further apart, under their words. The piano stays in the middle.',
      bars: hasBars ? 'This screen is taller, so it stays black above and below the picture.' : '',
    })),
  );
</script>

<div class="bar">
  <div class="sizes" role="group" aria-label="Size of the screen">
    {#each decks as { panel }, place (panel.inches)}
      <Button
        size="small"
        isOn={place === at}
        aria-pressed={place === at}
        onclick={() => {
          onpick(place);
        }}>{panel.inches} inch</Button
      >
    {/each}
  </div>
  <Button size="small" isOn={isTrueSize} aria-pressed={isTrueSize} onclick={ontruesize}
    >True size</Button
  >
  {#if isTrueSize}
    <Button size="small" onclick={onmeasure}>Measure again</Button>
  {/if}
  <Button size="small" onclick={onback}>Back</Button>
</div>
{#each about as words, line (line)}
  <p aria-live="polite"><b>{words.case}</b> {words.more} {words.bars}</p>
{/each}

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    align-items: center;
    gap: 0.4rem 1rem;
    padding: 0.6rem 1rem 0;
    font-size: 0.8rem;
  }
  .sizes {
    display: flex;
    gap: 0.4rem;
  }
  /* Always room for two lines. Then the deck is drawn just as large with every choice. */
  p {
    min-height: 2lh;
    margin: 0;
    padding: 0.4rem 1rem 0;
    font-size: 0.8rem;
    text-align: center;
  }
</style>
