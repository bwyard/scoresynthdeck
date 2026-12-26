<script lang="ts">
  import Button from '../sparks/Button.svelte';

  type Props = {
    name: string;
    /** How it is now. Without it there is nothing to change. */
    text: string | undefined;
    /** What the buttons do, for who can't see them. */
    less: string;
    more: string;
    onturn: (by: number) => void;
  };
  const { name, text, less, more, onturn }: Props = $props();
  const isOff = $derived(text === undefined);
</script>

<div role="group" aria-label={name}>
  <Button
    aria-label={less}
    disabled={isOff}
    onclick={() => {
      onturn(-1);
    }}>−</Button
  >
  <span>{name} <b>{text ?? ''}</b></span>
  <Button
    aria-label={more}
    disabled={isOff}
    onclick={() => {
      onturn(1);
    }}>+</Button
  >
</div>

<style>
  div {
    display: grid;
    grid-template-columns: 3.4em minmax(0, 1fr) 3.4em;
    align-items: center;
    gap: 0.4em;
    text-align: center;
  }
  b {
    color: var(--accent);
  }
</style>
