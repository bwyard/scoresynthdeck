<script lang="ts">
  import Button from '../sparks/Button.svelte';
  import type { Viewing } from '../viewing.svelte';

  type Props = {
    viewing: Viewing;
    /** What is looked at, from 0 to 1 of the whole sample. */
    around: number;
  };
  /** Makes a waveform larger, and goes along it. */
  const { viewing, around }: Props = $props();
  const CLOSER = 0.5;
</script>

<div role="group" aria-label="What is seen">
  <Button
    size="tight"
    aria-label="Closer"
    disabled={viewing.isClosest}
    onclick={() => viewing.zoom(CLOSER, around)}>+</Button
  >
  <Button
    size="tight"
    aria-label="Further away"
    disabled={viewing.isAll}
    onclick={() => viewing.zoom(1 / CLOSER, around)}>−</Button
  >
  <Button
    size="tight"
    aria-label="Earlier"
    disabled={viewing.from <= 0}
    onclick={() => viewing.move(-1)}>◀</Button
  >
  <Button size="tight" aria-label="Later" disabled={viewing.to >= 1} onclick={() => viewing.move(1)}
    >▶</Button
  >
</div>

<style>
  div {
    display: grid;
    grid-template-columns: 1fr 1fr;
    grid-auto-rows: var(--touch);
    gap: var(--gap);
    width: 7em;
  }
</style>
