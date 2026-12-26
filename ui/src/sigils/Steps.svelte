<script lang="ts">
  import { noteName } from '../notes';
  import { PIANO } from '../parts';
  import type { Session } from '../session.svelte';
  import { stepInBar } from '../song';

  type Props = { session: Session };
  const { session }: Props = $props();

  const steps = $derived(session.tape.song.steps[session.selected] ?? []);
  const now = $derived(stepInBar(session.tape.step));
  const isNamed = $derived(session.selected === PIANO);
</script>

<!-- In the same places as the pads, because every pad is one of them. -->
<section aria-label="Beat">
  {#each steps as note, at (at)}
    <button
      type="button"
      class={{ strong: at % 4 === 0, on: note !== null, now: now === at }}
      aria-label="Step {at + 1}"
      aria-pressed={note !== null}
      onclick={() => session.toggleStep(at)}
      >{note !== null && isNamed ? noteName(note) : at + 1}</button
    >
  {/each}
</section>

<style>
  section {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    grid-template-rows: repeat(4, 1fr);
    gap: 0.35rem;
  }
  button {
    padding: 0;
    font-size: 1rem;
  }
  .strong:not(.on) {
    background: #5d5669;
  }
  .now {
    box-shadow: inset 0 0 0 3px #fff;
  }
</style>
