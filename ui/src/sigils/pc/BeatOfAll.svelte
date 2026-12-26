<script lang="ts">
  import Where from '../../glyphs/Where.svelte';
  import { noteName } from '../../notes';
  import { colourOf, partName, PIANO } from '../../parts';
  import type { Session } from '../../session.svelte';
  import { stepInBar, STEPS } from '../../song';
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
      isChosen: part === session.selected,
      isPlaying: session.lights.isPlaying(part),
    })),
  );
  /** A pad is heard when its name is pressed. The piano has no sound of its own to give. */
  const pick = (event: PointerEvent, part: number) => {
    if (part !== PIANO) session.hitPad(`p${String(event.pointerId)}`, part);
  };
</script>

<!-- One row for every sound, which looks nothing like the pads. -->
<div>
  <Where
    message={session.message}
    path={['Beat', session.padName(session.selected)]}
    next="Click where a sound has to play"
  />
  <p class="row" aria-hidden="true">
    <span>Sound</span>
    {#each numbers as at (at)}
      <b class={{ first: at % 4 === 0, here: now === at }}>{at + 1}</b>
    {/each}
  </p>
  <Scroll>
    {#each rows as { part, name, steps, isChosen, isPlaying } (part)}
      <section
        class={['row', { chosen: isChosen }]}
        aria-label="Beat of {partName(part)}"
        style:--colour={colourOf(part)}
        {@attach isChosen && comeIntoView}
      >
        <button
          type="button"
          class={['name', { playing: isPlaying }]}
          aria-label="Hear {partName(part)}, {name}"
          onpointerdown={(event) => {
            pick(event, part);
          }}>{part === PIANO ? '' : part} {name}</button
        >
        {#each steps as note, at (at)}
          <button
            type="button"
            class={{ step: true, first: at % 4 === 0, on: note !== null, now: now === at }}
            aria-label="Step {at + 1} of {partName(part)}"
            aria-pressed={note !== null}
            onclick={() => session.toggleStep(at, part)}
            >{note !== null && part === PIANO ? noteName(note) : ''}</button
          >
        {/each}
      </section>
    {/each}
  </Scroll>
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    gap: 0.25rem;
  }
  .row {
    display: grid;
    grid-template-columns: 9.4rem repeat(16, minmax(0, 1fr));
    gap: 3px;
    margin: 0;
  }
  p {
    font-size: 0.75rem;
    line-height: 1.1;
    text-align: center;
  }
  p span {
    text-align: left;
    padding-left: 0.4rem;
  }
  b {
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
