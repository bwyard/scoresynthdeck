<script lang="ts">
  import Boxes from '../glyphs/Boxes.svelte';
  import type { Looping } from '../looping.svelte';
  import { barsText } from '../song';

  type Props = { looping: Looping; of?: 'part' | 'layer' };
  /** The same on every page that has it. It opens the box where the length is chosen. */
  const { looping, of = 'part' }: Props = $props();
  const boxes = $derived((of === 'layer' ? looping.layerBoxes : undefined) ?? looping.boxes);
  const length = $derived(barsText(boxes.count));
</script>

<button
  type="button"
  aria-label="Loop {length}"
  aria-expanded={looping.isOpen}
  onclick={() => {
    looping.open(of);
  }}
>
  <Boxes {boxes} />
  <span><small>Loop</small><b>{length}</b></span>
</button>

<style>
  button {
    flex: none;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.5em;
    width: 8.4em;
    height: var(--touch);
    padding: 0;
    line-height: 1.15;
    text-align: left;
  }
  small {
    font-size: 0.85rem;
  }
  b {
    display: block;
    white-space: nowrap;
  }
</style>
