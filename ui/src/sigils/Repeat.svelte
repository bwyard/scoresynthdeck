<script lang="ts">
  import { LENGTHS, TRIPLET } from '../repeating.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { repeating } = $derived(session);
  const { isOn, grid } = $derived(repeating);
</script>

<div role="group" aria-label="Hold to repeat">
  <span>Hold to repeat<small>Keys and pads</small></span>
  <Button size="tight" isOn={!isOn} aria-pressed={!isOn} onclick={repeating.turnOff}>Off</Button>
  {#each LENGTHS as { length, name } (length)}
    {const isChosen = $derived(isOn && grid.length === length)}
    <Button
      size="tight"
      isOn={isChosen}
      aria-pressed={isChosen}
      onclick={() => {
        repeating.choose(length);
      }}>{name}</Button
    >
  {/each}
  <Button
    size="tight"
    isOn={isOn && grid.triplet}
    aria-pressed={isOn && grid.triplet}
    disabled={!isOn}
    onclick={repeating.toggleTriplet}>{TRIPLET}</Button
  >
</div>

<style>
  div {
    display: grid;
    grid-template-columns: minmax(0, 1.6fr) repeat(6, minmax(0, 1fr));
    align-items: center;
    gap: 0.4rem;
  }
  span {
    white-space: nowrap;
    line-height: 1.2;
  }
  small {
    display: block;
    font-size: 0.8rem;
    opacity: 0.8;
  }
</style>
