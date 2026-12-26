<script lang="ts">
  import { colourOf, PIANO } from '../../parts';
  import { stepsText } from '../../song';
  import type { Session } from '../../session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const pads = $derived(
    session.parts
      .map((settings, part) => ({
        part,
        name: session.padName(part),
        steps: stepsText(session.tape.song.steps[part] ?? []),
        isLit: session.lights.isLit(part, settings.note),
      }))
      .filter(({ part }) => part !== PIANO),
  );
</script>

<div>
  <p>Pads: hit one to hear its sound</p>
  {#each pads as { part, name, steps, isLit } (part)}
    <button
      type="button"
      aria-label="Pad {part}, {name}"
      class={{ lit: isLit, chosen: session.selected === part }}
      style:--colour={colourOf(part)}
      onpointerdown={(event) => {
        session.hitPad(`p${String(event.pointerId)}`, part);
      }}
    >
      <small><span>{part}</span><span>{steps}</span></small>{name}
    </button>
  {/each}
</div>

<style>
  div {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    grid-template-rows: auto repeat(4, 1fr);
    gap: 0.5rem;
  }
  p {
    grid-column: 1 / -1;
    margin: 0;
    font-size: 0.85rem;
  }
  button {
    display: grid;
    align-content: space-between;
    border-top: 5px solid var(--colour);
    text-align: left;
    font-size: 0.78rem;
    touch-action: none;
  }
  .lit {
    background: var(--colour);
  }
  small {
    display: flex;
    justify-content: space-between;
  }
  .chosen {
    box-shadow: inset 0 0 0 2px var(--accent);
  }
</style>
