<script lang="ts">
  import { beatOf, isStepNow, notesIn, stepText } from '../hits';
  import { BEAT } from '../lengths';
  import { chanceText } from '../listing';
  import { noteName } from '../notes';
  import { colourOf, PIANO } from '../parts';
  import type { Session } from '../session.svelte';
  import { isTune } from '../song';

  type Props = { session: Session };
  const { session }: Props = $props();

  /** More dots than this do not fit on a step. */
  const MOST_DOTS = 5;
  const { beating, tape } = $derived(session);
  const beats = $derived(
    session.beatParts
      .filter((part) => part !== session.selected)
      .map((part) => ({ part, beat: beatOf(tape.song, part) })),
  );
  const isNamed = $derived(
    session.selected === PIANO ||
      isTune(notesIn(beatOf(tape.song, session.selected)), session.parts[session.selected]?.note),
  );
  const steps = $derived(
    beating.stepsOf(session.selected).map((one) => ({
      ...one,
      isNow: isStepNow(one, beating.ticks, tape.step),
      isStrong: one.at % BEAT === 0,
      others: (session.calm.has('other sounds') ? beats : [])
        .filter(({ beat }) => beat.some(({ at }) => at >= one.at && at < one.at + beating.ticks))
        .slice(0, MOST_DOTS),
    })),
  );
</script>

<!-- Two long rows, so that nobody takes them for the pads. -->
<section
  aria-label="Beat"
  style:--colour={colourOf(session.selected)}
  style:--steps={beating.columns}
>
  {#each steps as { step, at, note, chance, after, isNow, isStrong, others } (at)}
    <button
      type="button"
      class={{
        strong: isStrong,
        on: note !== null,
        sometimes: chance !== undefined,
        now: isNow,
      }}
      aria-label="Step {step + 1}{stepText({ chance, after })}"
      aria-pressed={note !== null}
      onclick={() => {
        session.calm.use('beat');
        void session.toggleHit(at);
      }}
    >
      <span>
        {note !== null && isNamed ? noteName(note) : step + 1}{#if chance !== undefined}<small
            >{chanceText(chance)}</small
          >{/if}{#if after}<em>+{after}</em>{/if}
      </span>
      <span class="dots">
        {#each others as { part } (part)}<i style:background={colourOf(part)}></i>{/each}
      </span>
    </button>
  {/each}
</section>

<style>
  section {
    display: grid;
    grid-template-columns: repeat(var(--steps), 1fr);
    grid-auto-rows: 1fr;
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
  /* It does not always play. */
  .sometimes {
    border: 2px dashed #1d1b22;
  }
  small {
    margin-left: 0.3em;
    font-size: 0.75em;
  }
  /* Notes that come before the next step. */
  em {
    margin-left: 0.3em;
    padding: 0 0.3em;
    color: #1d1b22;
    background: var(--colour);
    border-radius: 0.3em;
    font-style: normal;
    font-weight: bold;
  }
  .on em {
    color: #fff;
    background: #1d1b22;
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
