<script lang="ts">
  import { percent } from '../placing';
  import type { Boxed } from '../length';

  type Props = { boxes: Boxed };
  /** The loop with a box for every bar. The one that plays fills up. */
  const { boxes }: Props = $props();
  const IN_ROW = 4;
  const { at } = $derived(boxes);
  const all = $derived(Array.from({ length: boxes.count }, (_, box) => box));
</script>

<span aria-hidden="true" style:--columns={Math.min(boxes.count, IN_ROW)}>
  {#each all as box (box)}
    <i
      class={{ now: box === at, later: at !== null && box > at }}
      style:--part={box === at ? percent(boxes.part) : undefined}
    ></i>
  {/each}
</span>

<style>
  span {
    display: inline-grid;
    grid-template-columns: repeat(var(--columns), 0.7em);
    gap: 0.15em;
    vertical-align: -0.1em;
  }
  i {
    box-sizing: border-box;
    height: 0.9em;
    border-radius: 2px;
    background: var(--box, var(--accent));
  }
  /* Two rows are no higher than the words beside them. */
  i:nth-last-child(n + 5):first-child,
  i:nth-last-child(n + 5):first-child ~ i {
    height: 0.8em;
  }
  .now {
    border: 2px solid #fff;
    background: linear-gradient(90deg, #fff var(--part), var(--box, var(--accent)) 0);
  }
  .later {
    opacity: 0.5;
  }
</style>
