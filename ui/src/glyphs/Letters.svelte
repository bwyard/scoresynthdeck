<script lang="ts">
  import Button from '../sparks/Button.svelte';

  type Props = {
    text: string;
    onchange: (text: string) => void;
    /** For a name, which can have spaces and numbers, and begins with a capital. */
    isName?: boolean;
  };
  /** A to Z to tap, for a screen without a keyboard. */
  const { text, onchange, isName = false }: Props = $props();

  const DELETE = 'Delete';
  const CLEAR = 'Clear';
  const SPACE = 'Space';
  const LETTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ'.split('');
  const NUMBERS = '1234567890'.split('');
  const keys = $derived(
    isName ? [...NUMBERS, ...LETTERS, SPACE, DELETE, CLEAR] : [...LETTERS, DELETE, CLEAR],
  );
  const letterAfter = (key: string) => {
    const isFirst = text === '' || text.endsWith(' ');
    return isName && !isFirst ? key.toLowerCase() : key;
  };
  const after = (key: string) => {
    if (key === CLEAR) return '';
    if (key === SPACE) return `${text} `;
    return key === DELETE ? text.slice(0, -1) : text + letterAfter(key);
  };
</script>

<div class={['letters', { name: isName }]} role="group" aria-label="Letters">
  {#each keys as key (key)}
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
  .name {
    grid-template-columns: repeat(10, minmax(0, 1fr));
  }
  .letters > :global(button) {
    padding: 0;
    font-size: 0.95rem;
  }
</style>
