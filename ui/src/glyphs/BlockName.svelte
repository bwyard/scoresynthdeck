<script lang="ts">
  import { tick } from 'svelte';

  type Props = {
    name: string;
    /** Set for a block that somebody opens. */
    isOpened?: boolean;
  };
  /** The name above a block of sounds. */
  const { name, isOpened = false }: Props = $props();

  /** The block above it comes to the top, but never so that nothing of this one shows. */
  const comeIntoSight = (heading: HTMLElement) => {
    void tick().then(() => {
      const list = heading.parentElement;
      if (!list) return;
      const above = [...list.querySelectorAll('h3')].findLast(
        (other) => other.offsetTop < heading.offsetTop,
      );
      const chosen = list.querySelector<HTMLElement>('h3:last-of-type ~ [aria-pressed=true]');
      const shown = chosen ?? heading.nextElementSibling;
      const bottom = shown instanceof HTMLElement ? shown.offsetTop + shown.offsetHeight : 0;
      const top = (above ?? heading).offsetTop;
      list.scrollTop = Math.max(top, bottom - list.clientHeight) - list.offsetTop;
    });
  };
</script>

<h3 {@attach isOpened && comeIntoSight}>{name}</h3>

<style>
  h3 {
    grid-column: 1 / -1;
    margin: 0.25rem 0 0;
    font-size: 1rem;
    line-height: 1.2;
    opacity: 0.85;
  }
</style>
