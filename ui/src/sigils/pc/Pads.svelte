<script lang="ts">
  import { PIANO } from '../../parts';
  import { stepInBar, stepOf, stepsText } from '../../song';
  import type { Session } from '../../session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  /** With the beat open, every pad is a step of it. */
  const isBeat = $derived(session.side === 'beat');
  const now = $derived(stepInBar(session.tape.step));

  const pads = $derived(
    session.parts
      .map((settings, part) => ({
        part,
        name: session.nameFor(part),
        steps: stepsText(session.tape.song.steps[part] ?? []),
        isLit: session.lights.isLit(part, settings.note),
        isOn: stepOf(session.tape.song, session.selected, part - 1) !== null,
      }))
      .filter(({ part }) => part !== PIANO),
  );
</script>

<div>
  {#each pads as { part, name, steps, isLit, isOn } (part)}
    <button
      type="button"
      aria-label="Pad {part}, {isBeat ? 'a step of the beat' : name}"
      aria-pressed={isBeat ? isOn : undefined}
      class={isBeat
        ? { on: isOn, now: now === part - 1 }
        : { lit: isLit, chosen: session.selected === part }}
      onpointerdown={(event) => {
        session.hitPad(`p${String(event.pointerId)}`, part);
      }}
    >
      {#if isBeat}
        <strong>{part}</strong>{isOn ? 'Plays here' : ''}
      {:else}
        <small><span>{part}</span><span>{steps}</span></small>{name}
      {/if}
    </button>
  {/each}
</div>

<style>
  div {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    grid-template-rows: repeat(4, 1fr);
    gap: 0.5rem;
  }
  button {
    display: grid;
    align-content: space-between;
    text-align: left;
    font-size: 0.78rem;
    touch-action: none;
  }
  small {
    display: flex;
    justify-content: space-between;
  }
  strong {
    font-size: 1.3rem;
  }
  .now {
    box-shadow: inset 0 0 0 3px #fff;
  }
  .chosen {
    box-shadow: inset 0 0 0 2px var(--accent);
  }
</style>
