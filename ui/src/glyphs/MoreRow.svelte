<script lang="ts">
  import type { Snippet } from 'svelte';

  type Props = { name: string; children: Snippet };
  const { name, children }: Props = $props();
</script>

<div role="group" aria-label={name}>
  <span>{name}</span>
  {@render children()}
</div>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.3em 0.45em;
  }
  span {
    width: 6.2em;
    opacity: 0.8;
  }
</style>
