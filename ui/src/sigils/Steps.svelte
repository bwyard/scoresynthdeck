<script lang="ts">
  import StepButton from '../glyphs/StepButton.svelte';
  import { beatOf, isStepNow, notesIn, stepText } from '../hits';
  import { BEAT } from '../lengths';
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
      others: (session.showsOthers ? beats : [])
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
    <StepButton
      {isStrong}
      isOn={note !== null}
      {isNow}
      {chance}
      {after}
      label="Step {step + 1}{stepText({ chance, after })}"
      mark={note !== null && isNamed ? noteName(note) : step + 1}
      onclick={() => {
        session.calm.use('beat');
        void session.toggleHit(at);
      }}
    >
      <span class="dots">
        {#each others as { part } (part)}<i style:background={colourOf(part)}></i>{/each}
      </span>
    </StepButton>
  {/each}
</section>

<style>
  section {
    display: grid;
    grid-template-columns: repeat(var(--steps), 1fr);
    grid-auto-rows: 1fr;
    gap: 0.35rem;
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
