<script lang="ts">
  import { piecesOf } from '../help';

  type Props = { step: string };
  const { step }: Props = $props();
</script>

{#each piecesOf(step) as { text, isButton }, at (at)}{#if isButton}<b>{text}</b
    >{:else}{text}{/if}{/each}

<style>
  b {
    padding: 0 0.35em;
    background: var(--button);
    border-radius: 5px;
    white-space: nowrap;
  }
</style>
