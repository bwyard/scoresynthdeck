<script lang="ts">
  import type { Snippet } from 'svelte';
  import { on } from 'svelte/events';
  import { goInto } from '../over';
  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';

  type Props = { name: string; columns?: number; onclose: () => void; children: Snippet };
  /** What a page needs less often, over that page. Close is always at the same place. */
  const { name, columns = 1, onclose, children }: Props = $props();
  let isMoreBelow = $state(false);
  /** A list that ends right at a row looks as if that was all. */
  const watchEnd = (box: HTMLElement) => {
    const list = box.querySelector('[data-scrolls]');
    const look = () => {
      isMoreBelow = list !== null && list.scrollTop + list.clientHeight < list.scrollHeight - 8;
    };
    look();
    if (!list) return undefined;
    const changes = new MutationObserver(look);
    changes.observe(list, { childList: true, subtree: true });
    const stop = on(list, 'scroll', look);
    return () => {
      changes.disconnect();
      stop();
    };
  };
</script>

<section {@attach watchEnd} {@attach goInto('[data-chosen], .close button')}>
  <Scroll {name} {columns}>{@render children()}</Scroll>
  <div class="close" role="group" aria-label="Close this">
    <Button onclick={onclose}>Close</Button>
    {#if isMoreBelow}<span aria-hidden="true">▼<br />more</span>{/if}
  </div>
</section>

<style>
  section {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    grid-template-rows: minmax(0, 1fr);
    gap: 0.6em;
    min-height: 0;
    max-height: 100%;
    box-sizing: border-box;
    padding: 0.6em 0.8em;
    background: #2b2833;
    border: 2px solid var(--accent);
    border-radius: 12px;
    box-shadow: 0 12px 40px #000c;
  }
  .close {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    text-align: center;
  }
  span {
    line-height: 1.1;
    color: var(--accent);
  }
</style>
