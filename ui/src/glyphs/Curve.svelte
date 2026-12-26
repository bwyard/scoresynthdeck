<script lang="ts">
  import { piecesOf } from '../drawing';
  import type { Point } from '../types/Point';

  type Props = {
    line: readonly Point[];
    /** How long the loop is. */
    length: number;
    width: number;
    height: number;
    isNew?: boolean;
  };
  /** A drawn line. The louder it is, the thicker. */
  const { line, length, width, height, isNew = false }: Props = $props();
  const THINNEST = 3;
  const THICKER = 9;
</script>

<g class={{ new: isNew }}>
  {#each piecesOf(line, length) as { from, to, volume }, at (at)}
    <line
      x1={from[0] * width}
      y1={from[1] * height}
      x2={to[0] * width}
      y2={to[1] * height}
      stroke-width={THINNEST + THICKER * volume}
    />
  {/each}
</g>

<style>
  line {
    stroke: #a5f0cd;
    stroke-linecap: round;
  }
  .new line {
    stroke: var(--accent);
  }
</style>
