<script lang="ts">
  import { noteName } from '../notes';
  import { partName, PIANO } from '../parts';
  import type { Session } from '../session.svelte';
  import { stepInBar } from '../song';

  type Props = { session: Session };
  const { session }: Props = $props();

  const steps = $derived(session.tape.song.steps[session.selected] ?? []);
  const now = $derived(stepInBar(session.tape.step));
  const isNamed = $derived(session.selected === PIANO);
</script>

<section>
  <div>
    <span>Beat for {partName(session.selected)}</span>
    <small>tap boxes, then Play</small>
  </div>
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
    grid-template-columns: 104px repeat(16, 1fr);
    gap: 0.35rem;
    align-items: center;
    font-size: 0.8rem;
  }
  /* Two rows on the small screen, so that a finger hits the right one. */
  :global(.device) section {
    grid-template-columns: repeat(8, 1fr);
    grid-template-rows: repeat(2, 1fr);
  }
  :global(.device) button {
    height: 100%;
    font-size: 1rem;
  }
  div {
    display: grid;
  }
  small {
    font-size: 0.68rem;
    opacity: 0.75;
  }
  :global(.device) div {
    display: none;
  }
  button {
    height: 40px;
    padding: 0;
    font-size: 0.72rem;
  }
  .strong:not(.on) {
    background: #5d5669;
  }
  .now {
    box-shadow: inset 0 0 0 3px #fff;
  }
</style>
