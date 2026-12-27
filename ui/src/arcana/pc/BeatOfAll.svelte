<script lang="ts">
  import { partText } from '../../arranging';
  import DeckBeat from '../deck/DeckBeat.svelte';
  import Where from '../../glyphs/Where.svelte';
  import { noteName } from '../../notes';
  import { colourOf, partName, PIANO } from '../../parts';
  import type { Session } from '../../session.svelte';
  import { isTune, stepInBar, STEPS } from '../../song';
  import Button from '../../sparks/Button.svelte';
  import Scroll from '../../sparks/Scroll.svelte';
  import { comeIntoView } from '../../steer';

  type Props = { session: Session };
  const { session }: Props = $props();

  const now = $derived(stepInBar(session.tape.step));
  const numbers = Array.from({ length: STEPS }, (_, at) => at);
  const rows = $derived(
    session.beatParts.map((part) => ({
      part,
      name: part === PIANO ? 'Piano' : session.padName(part),
      steps: session.tape.song.steps[part] ?? [],
      isNamed:
        part === PIANO || isTune(session.tape.song.steps[part] ?? [], session.parts[part]?.note),
      isChosen: part === session.selected,
      isPlaying: session.lights.isPlaying(part),
    })),
  );
  const pick = (event: PointerEvent, part: number) => {
    session.hitRow(`p${String(event.pointerId)}`, part);
  };
  const next = $derived(
    session.stepNote === undefined
      ? 'Click a step to add the sound'
      : `Click a step to add ${noteName(session.stepNote)}`,
  );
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
  <div>
    <Where
      message={session.message}
      path={['Beat', session.padName(session.selected), partText(session.tape.song)]}
      {next}
    />
    <p class="row">
      <Button
        size="small"
        onclick={() => {
          session.showOneSound(true);
        }}>Show one sound</Button
      >
      {#each numbers as at (at)}
        <b aria-hidden="true" class={{ first: at % 4 === 0, here: now === at }}>{at + 1}</b>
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
                aria-label="Sound before"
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
              <button type="button" aria-label="Sound after" onclick={session.commands.nextSound}
                >▶</button
              >
            {/if}
          </span>
          {#each steps as note, at (at)}
            <button
              type="button"
              class={{ step: true, first: at % 4 === 0, on: note !== null, now: now === at }}
              aria-label="Step {at + 1} of {partName(part)}"
              aria-pressed={note !== null}
              onclick={() => session.toggleStep(at, part)}
              >{note !== null && isNamed ? noteName(note) : ''}</button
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
    grid-template-columns: 11rem repeat(16, minmax(0, 1fr));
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
  .step.now {
    box-shadow: inset 0 0 0 2px #fff;
  }
</style>
