<script lang="ts">
  import { partName, PIANO } from './parts';
  import type { Session } from './session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const chosen = $derived(session.part?.sound);
  const target = $derived(session.selected === PIANO ? 'the piano' : partName(session.selected));
</script>

<div>
  <h2>Pick a sound for {target}</h2>
  {#each session.sounds as { name }, at (name)}
    <button
      class={{ on: chosen === at }}
      aria-pressed={chosen === at}
      onclick={() => {
        session.choose(at);
      }}
    >
      {name}
    </button>
  {/each}
</div>

<style>
  div {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    grid-template-rows: auto repeat(8, 1fr);
    gap: 0.35rem;
  }
  :global(.device) div {
    grid-template-columns: repeat(6, 1fr);
    grid-template-rows: auto repeat(4, 1fr);
  }
  button {
    padding: 0.1rem;
    font-size: 0.82rem;
  }
</style>
