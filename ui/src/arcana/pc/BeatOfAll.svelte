<script lang="ts">
  import { partText } from '../../arranging';
  import { PAGE_NAMES } from '../../click-names';
  import { COMMANDS } from '../../commands';
  import { beatOf, isStepNow, notesIn, stepText } from '../../hits';
  import DeckBeat from '../deck/DeckBeat.svelte';
  import Where from '../../glyphs/Where.svelte';
  import { BEAT } from '../../lengths';
  import { noteName } from '../../notes';
  import { colourOf, partName, PIANO } from '../../parts';
  import type { Session } from '../../session.svelte';
  import { isTune } from '../../song';
  import BackToGrid from '../../sigils/BackToGrid.svelte';
  import StepLength from '../../sigils/StepLength.svelte';
  import StepPages from '../../sigils/StepPages.svelte';
  import Button from '../../sparks/Button.svelte';
  import Scroll from '../../sparks/Scroll.svelte';
  import { comeIntoView } from '../../steer';

  type Props = { session: Session };
  const { session }: Props = $props();

  const { beating, tape } = $derived(session);
  const stepsOf = (part: number) =>
    beating.stepsOf(part).map((one) => ({
      ...one,
      isFirst: one.at % BEAT === 0,
      isNow: isStepNow(one, beating.ticks, tape.step),
    }));
  const numbers = $derived(stepsOf(PIANO));
  const missed = $derived(beating.missedBy(session.beatParts));
  const rows = $derived(
    session.beatParts.map((part) => ({
      part,
      name: part === PIANO ? 'Piano' : session.padName(part),
      steps: stepsOf(part),
      isNamed:
        part === PIANO || isTune(notesIn(beatOf(tape.song, part)), session.parts[part]?.note),
      isChosen: part === session.selected,
      isPlaying: session.lights.isPlaying(part),
    })),
  );
  const pick = (event: PointerEvent, part: number) => {
    session.hitRow(`p${String(event.pointerId)}`, part);
  };
  const tip = $derived(
    session.stepNote === undefined
      ? 'Click a step to add the sound'
      : `Click a step to add ${noteName(session.stepNote)}`,
  );
  const next = $derived(missed ?? tip);
</script>

<!-- One row for every sound, which looks nothing like the pads. -->
{#if session.isOneSound}
  <DeckBeat
    {session}
    onall={() => {
      session.showOneSound(false);
    }}
  />
{:else}
  <div style:--steps={numbers.length}>
    <Where
      news={session.news}
      path={[PAGE_NAMES.beat, session.padName(session.selected), partText(session.tape.song)]}
      {next}
    >
      {#snippet before()}<BackToGrid {session} />{/snippet}
      <StepPages {beating} />
      <StepLength {beating} />
    </Where>
    <p class="row">
      <Button
        size="small"
        onclick={() => {
          session.showOneSound(true);
        }}>Show one sound</Button
      >
      {#each numbers as { step, isFirst, isNow } (step)}
        <b aria-hidden="true" class={{ first: isFirst, here: isNow }}>{step + 1}</b>
      {/each}
    </p>
    <Scroll>
      {#each rows as { part, name, steps, isNamed, isChosen, isPlaying } (part)}
        <section
          class={['row', { chosen: isChosen }]}
          aria-label="Beat of {partName(part)}"
          style:--colour={colourOf(part)}
          {@attach isChosen && comeIntoView}
        >
          <span class="sound">
            {#if isChosen}
              <button
                type="button"
                aria-label={COMMANDS.previousSound}
                onclick={session.commands.previousSound}>◀</button
              >
            {/if}
            <button
              type="button"
              class={['name', { playing: isPlaying }]}
              aria-label="Hear {partName(part)}, {name}"
              onpointerdown={(event) => {
                pick(event, part);
              }}>{part === PIANO ? '' : part} {name}</button
            >
            {#if isChosen}
              <button
                type="button"
                aria-label={COMMANDS.nextSound}
                onclick={session.commands.nextSound}>▶</button
              >
            {/if}
          </span>
          {#each steps as { step, at, note, chance, after, isFirst, isNow } (at)}
            <button
              type="button"
              class={{
                step: true,
                first: isFirst,
                on: note !== null,
                sometimes: chance !== undefined,
                now: isNow,
              }}
              aria-label="Step {step + 1} of {partName(part)}{stepText({ chance, after })}"
              aria-pressed={note !== null}
              onclick={() => session.toggleHit(at, part)}
              >{note !== null && isNamed ? noteName(note) : ''}{#if after}<em>+{after}</em
                >{/if}</button
            >
          {/each}
        </section>
      {/each}
    </Scroll>
  </div>
{/if}

<style>
  div {
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    gap: 0.25rem;
  }
  .row {
    display: grid;
    grid-template-columns: 11rem repeat(var(--steps), minmax(0, 1fr));
    gap: 3px;
    margin: 0;
  }
  p {
    font-size: 0.75rem;
    line-height: 1.1;
    text-align: center;
  }
  .sound {
    display: flex;
    gap: 3px;
    min-width: 0;
  }
  .sound button:not(.name) {
    flex: none;
    width: 1.1rem;
  }
  b {
    align-self: center;
    padding-block: 2px;
    font-weight: normal;
    opacity: 0.6;
  }
  b.first {
    font-weight: bold;
    opacity: 1;
  }
  b.here {
    color: #1d1b22;
    background: #fff;
    border-radius: 4px;
    opacity: 1;
  }
  /* A mouse needs less room than a finger, and then more sounds can be seen at once. */
  div :global(.row button) {
    min-height: 27px;
  }
  button {
    padding: 0;
    border-bottom: 0;
    border-radius: 4px;
    font-size: 0.7rem;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    padding: 0 0.4rem;
    border-left: 5px solid var(--colour);
    background: none;
    font-size: 0.85rem;
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .chosen .name {
    background: #4a4555;
    font-weight: bold;
  }
  .step {
    background: #37333f;
  }
  .step.first {
    background: #5d5669;
  }
  .step.on,
  .name.playing {
    color: var(--on-accent);
    background: var(--colour);
  }
  /* It does not always play. */
  .step.sometimes {
    border: 2px dashed #1d1b22;
  }
  /* Notes that come before the next step. */
  em {
    color: var(--colour);
    font-style: normal;
    font-weight: bold;
  }
  .on em {
    color: inherit;
  }
  .step.now {
    box-shadow: inset 0 0 0 2px #fff;
  }
</style>
