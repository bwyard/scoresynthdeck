<script lang="ts">
  import type { Session } from './session.svelte';
  import { savedAt } from './song';
  import Where from './Where.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

<div class="songs">
  <Where {session} path={['Songs']} next="Pick a song to open it" />
  <div class="list">
    {#each session.tape.saved as name (name)}
      <button type="button" onclick={() => session.open(name)}>{savedAt(name)}</button>
    {:else}
      <p>No saved songs yet. Save puts this one here.</p>
    {/each}
  </div>
</div>

<style>
  .songs {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.4rem;
    min-height: 0;
  }
  .list {
    display: grid;
    align-content: start;
    gap: 0.4rem;
    overflow-y: auto;
  }
</style>
