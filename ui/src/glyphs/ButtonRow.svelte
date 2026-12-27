<script lang="ts">
  import type { Snippet } from 'svelte';

  type Props = { children: Snippet };
  const { children }: Props = $props();
</script>

<!-- Buttons beside each other, each as wide as its words need. -->
<div>{@render children()}</div>

<style>
  div {
    display: grid;
    grid-auto-columns: auto;
    grid-auto-flow: column;
    gap: 0.3em;
    white-space: nowrap;
  }
</style>
