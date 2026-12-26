<script lang="ts">
  import Button from '../sparks/Button.svelte';

  type Props = { text: string; onchange: (text: string) => void };
  /** A to Z to tap, for a screen without a keyboard. */
  const { text, onchange }: Props = $props();

  const LETTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ'.split('');
  /** The place in the text stays chosen, so that somebody can also go on typing. */
  const keepFocus = (event: MouseEvent) => {
    event.preventDefault();
  };
</script>

<div role="group" aria-label="Letters">
  {#each LETTERS as letter (letter)}
    <Button
      onmousedown={keepFocus}
      onclick={() => {
        onchange(text + letter);
      }}>{letter}</Button
    >
  {/each}
  <Button
    size="tight"
    onmousedown={keepFocus}
    onclick={() => {
      onchange(text.slice(0, -1));
    }}>Delete</Button
  >
  <Button
    size="tight"
    onmousedown={keepFocus}
    onclick={() => {
      onchange('');
    }}>Start again</Button
  >
</div>

<style>
  div {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    grid-template-rows: repeat(6, minmax(0, 1fr));
    gap: 0.3rem;
    min-height: 0;
  }
  div > :global(:nth-child(n + 27)) {
    grid-column: span 2;
  }
</style>
