<script lang="ts">
  import type { Beating } from '../beating.svelte';
  import Turner from '../glyphs/Turner.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { beating: Beating };
  /** How long the steps of the beat are, and which of them are shown when there are many. */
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
<span>
  <Turner
    name=""
    label="How long a step is"
    text={beating.gridText}
    less="Longer steps"
    more="Shorter steps"
    onturn={beating.gridBy}
  />
</span>

<style>
  div,
  span {
    flex: none;
  }
  div {
    display: flex;
    align-items: center;
    gap: 0.4em;
  }
  /* Wide enough for a finger. */
  div > :global(button) {
    min-width: 2.75em;
  }
  /* As wide as it gets, so that the buttons stay under the finger. */
  b {
    flex: none;
    width: 8.6em;
    text-align: center;
    white-space: nowrap;
  }
  span {
    width: 14.5em;
  }
</style>
