<script lang="ts">
  import type { Session } from '../session.svelte';
  import { savedAt } from '../song';
  import Where from '../glyphs/Where.svelte';

  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

<div class="songs">
  <Where news={session.news} path={['Menu', 'Songs']} next="Pick a song to open it" />
  <Scroll name="Other songs">
    {#each session.tape.saved as name (name)}
      <Button onclick={() => session.open(name)}>{savedAt(name)}</Button>
    {:else}
      <p>No other songs yet. Save or New puts this one here.</p>
    {/each}
  </Scroll>
</div>

<style>
  .songs {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    /* Long news never makes the list wider. */
    grid-template-columns: minmax(0, 1fr);
    gap: 0.4rem;
    min-height: 0;
  }
</style>
