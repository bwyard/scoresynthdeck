<script lang="ts">
  import { COMMANDS } from '../../commands';
  import { playsTune, stepText } from '../../hits';
  import { noteName } from '../../notes';
  import { colourOf, partName, PIANO } from '../../parts';
  import type { Session } from '../../session.svelte';
  import { comeIntoView } from '../../steer';

  type Props = { session: Session; part: number };
  const { session, part }: Props = $props();
  const { beating, commands, tape } = $derived(session);
  const name = $derived(part === PIANO ? 'Piano' : session.padName(part));
  const isChosen = $derived(part === session.selected);
  const isNamed = $derived(playsTune(tape.song, part, session.parts[part]?.note));
</script>

<section
  class={{ chosen: isChosen }}
  aria-label="Beat of {partName(part)}"
  style:--colour={colourOf(part)}
  {@attach isChosen && comeIntoView}
>
  <span class="sound">
    {#if isChosen}
      <button type="button" aria-label={COMMANDS.previousSound} onclick={commands.previousSound}
        >◀</button
      >
    {/if}
    <button
      type="button"
      class={['name', { playing: session.lights.isPlaying(part) }]}
      aria-label="Hear {partName(part)}, {name}"
      onpointerdown={(event) => {
        session.hitRow(`p${String(event.pointerId)}`, part);
      }}>{part === PIANO ? '' : part} {name}</button
    >
    {#if isChosen}
      <button type="button" aria-label={COMMANDS.nextSound} onclick={commands.nextSound}>▶</button>
    {/if}
  </span>
  {#each beating.stepsOf(part) as { step, at, note, chance, after, isStrong, isNow } (at)}
    <button
      type="button"
      class={{
        step: true,
        strong: isStrong,
        on: note !== null,
        sometimes: chance !== undefined,
        now: isNow,
      }}
      aria-label="Step {step + 1} of {partName(part)}{stepText({ chance, after })}"
      aria-pressed={note !== null}
      onclick={() => session.toggleHit(at, part)}
      >{note !== null && isNamed ? noteName(note) : ''}{#if after}<em>+{after}</em>{/if}</button
    >
  {/each}
</section>

<style>
  section {
    display: grid;
    grid-template-columns: var(--places);
    gap: 3px;
  }
  .sound {
    display: flex;
    gap: 3px;
    min-width: 0;
  }
  button {
    padding: 0;
    border-bottom: 0;
    border-radius: 4px;
    font-size: 0.7rem;
  }
  /* A mouse needs less room than a finger, and the screen makes every button larger. */
  section button[type] {
    min-height: 27px;
  }
  .sound button:not(.name) {
    flex: none;
    width: 1.1rem;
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
  .strong {
    background: #5d5669;
  }
  .step.on,
  .name.playing {
    color: var(--on-accent);
    background: var(--colour);
  }
  .sometimes {
    border: 2px dashed #1d1b22;
  }
  em {
    color: var(--colour);
    font-style: normal;
    font-weight: bold;
  }
  .on em {
    color: inherit;
  }
  .now {
    box-shadow: inset 0 0 0 2px #fff;
  }
</style>
