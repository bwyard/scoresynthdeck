<script lang="ts">
  import type { Snippet } from 'svelte';

  type Props = {
    columns?: number;
    /** What is in it, when nothing around it says so. */
    name?: string;
    children: Snippet;
  };
  /** A list that goes on below. The arrows know it by its `data-scrolls`. */
  const { columns = 1, name, children }: Props = $props();
</script>

<div
  data-scrolls
  role={name === undefined ? undefined : 'group'}
  aria-label={name}
  style:--columns={columns}
>
  {@render children()}
</div>

<style>
  /* The edge leaves room for the line around what the arrows are at. */
  div {
    display: grid;
    grid-template-columns: repeat(var(--columns), minmax(0, 1fr));
    align-content: start;
    /* WebKit makes a row too low for a name of two lines. */
    grid-auto-rows: max-content;
    gap: 0.3rem;
    min-height: 0;
    margin: -4px;
    padding: 4px;
    overflow-y: auto;
    scrollbar-width: none;
  }
  /* With a mouse it is seen that there is more. A finger needs the room more. */
  @media (pointer: fine) {
    div {
      scrollbar-width: thin;
      scrollbar-color: #6a6375 transparent;
    }
  }
  /* What comes into view brings a part of its neighbour, so that the list is seen to go on. */
  div > :global(*) {
    scroll-margin-block: 1.4rem;
  }
</style>
