<script lang="ts">
  import type { Beating } from '../beating.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { beating: Beating };
  /** Which steps of the beat are shown, when there are too many for one page. */
  const { beating }: Props = $props();
</script>

{#if beating.hasPages}
  <div role="group" aria-label="Which beats">
    <Button
      size="tight"
      aria-label="Beats before"
      disabled={!beating.canGo.back}
      onclick={() => {
        beating.turnPage(-1);
      }}>▲</Button
    >
    <b>{beating.pageText}</b>
    <Button
      size="tight"
      aria-label="Next beats"
      disabled={!beating.canGo.on}
      onclick={() => {
        beating.turnPage(1);
      }}>▼</Button
    >
  </div>
{/if}

<style>
  div {
    flex: none;
    display: flex;
    align-items: center;
    gap: 0.4em;
  }
  /* Wide enough for a finger. */
  div > :global(button) {
    min-width: 2.75em;
  }
  /* As wide as it gets in any font, so that the buttons stay under the finger. */
  b {
    flex: none;
    width: 11em;
    text-align: center;
    white-space: nowrap;
  }
</style>
