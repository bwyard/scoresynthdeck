<script lang="ts">
  import type { Session } from './session.svelte';
  import { savedAt } from './song';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

<div class="songs">
  <h2>Open a song</h2>
  {#each session.tape.saved as name (name)}
    <button onclick={() => session.open(name)}>{savedAt(name)}</button>
  {:else}
    <p>No saved songs yet.</p>
  {/each}
</div>

<style>
  div {
    display: grid;
    align-content: start;
    gap: 0.4rem;
    overflow-y: auto;
  }
</style>
