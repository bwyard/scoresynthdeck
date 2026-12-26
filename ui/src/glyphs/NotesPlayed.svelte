<script lang="ts">
  import { chordName } from '../chords';
  import type { Lights } from '../lights.svelte';
  import { noteName } from '../notes';
  import { PIANO } from '../parts';

  type Props = { lights: Lights };
  const { lights }: Props = $props();

  const held = $derived(lights.held(PIANO));
  const looped = $derived(lights.looped(PIANO).filter((note) => !held.includes(note)));
  const chord = $derived(chordName(held));
</script>

<div role="group" aria-label="Notes that play">
  {#if chord}<em>{chord}</em>{/if}
  {#each held as note (note)}<b>{noteName(note)}</b>{/each}
  {#each looped as note (note)}<span title="From the loop">{noteName(note)}</span>{/each}
</div>

<style>
  div {
    display: flex;
    align-items: baseline;
    gap: 0.6rem;
    min-width: 0;
    overflow: hidden;
    font-size: 1.3rem;
  }
  em {
    font-style: normal;
    color: var(--accent);
  }
  span {
    color: #6fb0ff;
  }
</style>
