<script lang="ts">
  import Button from '../sparks/Button.svelte';

  type Props = {
    name: string;
    /** For who can't see it, when it has no name because the rest is clear. */
    label?: string;
    /** How it is now. Without it there is nothing to change. */
    text: string | undefined;
    /** What the buttons do, for who can't see them. */
    less: string;
    more: string;
    onturn: (by: number) => void;
    /** Something to press in the place of how it is now. */
    fix?: { readonly name: string; readonly onclick: () => void } | undefined;
  };
  const { name, label = name, text, less, more, onturn, fix }: Props = $props();
  const isOff = $derived(text === undefined);
</script>

<div role="group" aria-label={label}>
  <Button
    aria-label={less}
    disabled={isOff}
    onclick={() => {
      onturn(-1);
    }}>−</Button
  >
  {#if fix}
    <Button onclick={fix.onclick}>{fix.name}</Button>
  {:else}
    <span>{name} <b>{text ?? ''}</b></span>
  {/if}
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
    white-space: nowrap;
  }
  b {
    color: var(--accent);
  }
</style>
