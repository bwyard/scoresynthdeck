<script lang="ts">
  import Button from '../sparks/Button.svelte';

  type Props = { text: string; onchange: (text: string) => void };
  /** A to Z to tap, for a screen without a keyboard. */
  const { text, onchange }: Props = $props();

  const DELETE = 'Delete';
  const CLEAR = 'Clear';
  const KEYS = [...'ABCDEFGHIJKLMNOPQRSTUVWXYZ'.split(''), DELETE, CLEAR];
  const after = (key: string) => {
    if (key === CLEAR) return '';
    return key === DELETE ? text.slice(0, -1) : text + key;
  };
</script>

<div class="letters" role="group" aria-label="Letters">
  {#each KEYS as key (key)}
    <Button
      size="tight"
      onmousedown={(event: MouseEvent) => {
        // The place in the text stays chosen, so that somebody can also go on typing.
        event.preventDefault();
      }}
      onclick={() => {
        onchange(after(key));
      }}>{key}</Button
    >
  {/each}
</div>

<style>
  .letters {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    /* Narrow between the letters, so that Delete fits in wide letters too. */
    gap: 0.3rem 0.12rem;
    min-height: 0;
  }
  .letters > :global(button) {
    padding: 0;
    font-size: 0.95rem;
  }
</style>
