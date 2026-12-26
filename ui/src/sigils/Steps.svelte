<script lang="ts">
  import { noteName } from '../notes';
  import { colourOf, PIANO } from '../parts';
  import type { Session } from '../session.svelte';
  import { isTune, stepInBar, stepOf } from '../song';

  type Props = { session: Session };
  const { session }: Props = $props();

  /** More dots than this do not fit on a step. */
  const MOST_DOTS = 5;
  const now = $derived(stepInBar(session.tape.step));
  const isNamed = $derived(
    session.selected === PIANO ||
      isTune(
        session.tape.song.steps[session.selected] ?? [],
        session.parts[session.selected]?.note,
      ),
  );
  const steps = $derived(
    (session.tape.song.steps[session.selected] ?? []).map((note, at) => ({
      note,
      others: session.beatParts
        .filter((part) => part !== session.selected && stepOf(session.tape.song, part, at) !== null)
        .slice(0, MOST_DOTS),
    })),
  );
</script>

<!-- Two long rows, so that nobody takes them for the pads. -->
<section aria-label="Beat" style:--colour={colourOf(session.selected)}>
  {#each steps as { note, others }, at (at)}
    <button
      type="button"
      class={{ strong: at % 4 === 0, on: note !== null, now: now === at }}
      aria-label="Step {at + 1}"
      aria-pressed={note !== null}
      onclick={() => session.toggleStep(at)}
    >
      {note !== null && isNamed ? noteName(note) : at + 1}
      <span class="dots">
        {#each others as part (part)}<i style:background={colourOf(part)}></i>{/each}
      </span>
    </button>
  {/each}
</section>

<style>
  section {
    display: grid;
    grid-template-columns: repeat(8, 1fr);
    gap: 0.35rem;
  }
  button {
    display: grid;
    align-content: center;
    justify-items: center;
    gap: 0.2rem;
    padding: 0;
    font-size: 1rem;
  }
  .strong:not(.on) {
    background: #5d5669;
  }
  .on {
    background: var(--colour);
  }
  .now {
    box-shadow: inset 0 0 0 3px #fff;
  }
  .dots {
    display: flex;
    gap: 3px;
    height: 7px;
  }
  i {
    width: 7px;
    border-radius: 50%;
    box-shadow: 0 0 0 1px #1d1b22;
  }
</style>
