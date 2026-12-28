<script lang="ts">
  import { tick } from 'svelte';

  type Props = {
    name: string;
    /** Set when this and what is under it should get all the room. */
    isAtTop?: boolean;
  };
  /** The name above a block of sounds. */
  const { name, isAtTop = false }: Props = $props();

  const comeToTop = (heading: HTMLElement) => {
    void tick().then(() => {
      const list = heading.parentElement;
      if (list) list.scrollTop = heading.offsetTop - list.offsetTop;
    });
  };
</script>

<h3 {@attach isAtTop && comeToTop}>{name}</h3>

<style>
  h3 {
    grid-column: 1 / -1;
    margin: 0.25rem 0 0;
    font-size: 1rem;
    line-height: 1.2;
    opacity: 0.85;
  }
</style>
