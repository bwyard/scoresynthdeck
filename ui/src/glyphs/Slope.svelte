<script lang="ts">
  import { slopeOf } from '../slope';
  import type { Sweep } from '../types/Sweep';

  type Props = Pick<Sweep, 'points' | 'ticks'>;
  /** How far up a knob is during a slow move. */
  const { points, ticks }: Props = $props();
</script>

<svg viewBox="0 -4 100 108" preserveAspectRatio="none" aria-hidden="true">
  <polyline points={slopeOf({ points, ticks })} />
</svg>

<style>
  svg {
    width: 100%;
    height: 3.2em;
    background: var(--button);
    border-radius: 5px;
  }
  polyline {
    fill: none;
    stroke: var(--accent);
    stroke-width: 3px;
    vector-effect: non-scaling-stroke;
  }
</style>
