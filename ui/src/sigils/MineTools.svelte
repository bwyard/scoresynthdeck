<script lang="ts">
  import { keptName } from '../ready';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  /** What can be done with kept sounds, above their list. */
  const { session }: Props = $props();
  const { mine } = $derived(session);
</script>

{#if mine.isAsking && mine.chosen}
  <p role="alert">Throw {keptName(mine.chosen)} away for good? Songs that have it keep it.</p>
  <div>
    <Button size="tight" onclick={mine.ask}>No</Button>
    <Button size="tight" onclick={mine.throwAway}>Yes, throw away</Button>
  </div>
{:else}
  <div role="group" aria-label="My sounds">
    <Button size="tight" onclick={mine.beginKeeping}>Keep this sound</Button>
    <Button
      size="tight"
      disabled={!mine.chosen || mine.chosen.part === null}
      onclick={mine.beginRenaming}>Rename</Button
    >
    <Button size="tight" disabled={!mine.chosen} onclick={mine.ask}>Throw away</Button>
  </div>
  {#if mine.chosen?.problem}
    <p>You can't use this one: {mine.chosen.problem}.</p>
  {/if}
{/if}

<style>
  div {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(0, 1fr);
    gap: 0.3em;
  }
  p {
    margin: 0;
    font-size: 0.85rem;
  }
</style>
