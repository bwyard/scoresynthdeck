<script lang="ts">
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import Lengths from './Lengths.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { repeating } = $derived(session);
  const { isOn, grid } = $derived(repeating);
</script>

<div role="group" aria-label="Hold to repeat">
  <span>Hold to repeat<small>Keys and pads</small></span>
  <Button size="tight" isOn={!isOn} aria-pressed={!isOn} onclick={repeating.turnOff}>Off</Button>
  <Lengths
    grid={isOn ? grid : undefined}
    onlength={repeating.choose}
    ontriplet={repeating.toggleTriplet}
  />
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
