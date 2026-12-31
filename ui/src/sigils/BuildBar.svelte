<script lang="ts">
  import { isArranged, orderOf } from '../arranging';
  import { COMMANDS } from '../commands';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { arranging, tape } = $derived(session);
  const hasOrder = $derived(isArranged(tape.song));
  const PLAYS = [
    { name: 'This part', what: 'part' },
    { name: 'Whole song', what: 'whole' },
  ] as const;
</script>

<footer role="group" aria-label="Bottom bar">
  {#if hasOrder}
    <span>Play</span>
    {#each PLAYS as { name, what } (what)}
      {const isOn = $derived(tape.plays === what)}
      <Button {isOn} aria-pressed={isOn} onclick={() => tape.play(what)}>{name}</Button>
    {/each}
  {/if}
  <i></i>
  <Button onclick={() => session.show('grid')}>{COMMANDS.beat}</Button>
  <Button disabled={!arranging.canAdd} onclick={arranging.add}>Add</Button>
  <Button disabled={!arranging.canAdd} onclick={arranging.copy}>Copy</Button>
  {#if hasOrder}
    <Button disabled={orderOf(tape.song).length === 1} onclick={arranging.remove}>Take out</Button>
  {/if}
</footer>

<style>
  footer {
    display: flex;
    align-items: center;
    gap: 0.5em;
  }
  footer > :global(button) {
    min-height: var(--touch);
  }
  span {
    opacity: 0.7;
  }
  i {
    flex: 1;
  }
</style>
