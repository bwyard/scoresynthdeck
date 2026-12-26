<script lang="ts">
  type Props = { wave: readonly number[] };
  /** From -1 to 1. */
  const { wave }: Props = $props();

  const MIDDLE = 20;
  const points = $derived(
    wave.map((x, at) => `${String((at * 100) / wave.length)},${String(MIDDLE - x * 19)}`).join(' '),
  );
</script>

<div>
  <svg viewBox="0 0 100 40" preserveAspectRatio="none" aria-hidden="true"><polyline {points} /></svg
  >
</div>

<style>
  div {
    position: relative;
    min-height: 0;
  }
  /* Out of the flow, because WebKit otherwise makes it as tall as its own proportions ask. */
  svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  polyline {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    vector-effect: non-scaling-stroke;
  }
</style>
