<script lang="ts">
  import { colourOf, PIANO } from '../../parts';
  import { beatOf, notesIn } from '../../hits';
  import { stepsText } from '../../song';
  import type { Session } from '../../session.svelte';
  import MainVolume from './MainVolume.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const pads = $derived(
    session.parts
      .map((_, part) => ({
        part,
        name: session.padName(part),
        steps: stepsText(notesIn(beatOf(session.tape.song, part))),
        isLit: session.lights.isPlaying(part),
      }))
      .filter(({ part }) => part !== PIANO),
  );
</script>

<div class="pads">
  <header>
    <p>Pads: hit one to hear its sound</p>
    <MainVolume {session} />
  </header>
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
  .pads {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    grid-template-rows: auto repeat(4, 1fr);
    gap: 8px;
  }
  header {
    grid-column: 1 / -1;
    display: flex;
    justify-content: space-between;
    gap: 8px;
    font-size: 13.6px;
    white-space: nowrap;
  }
  p {
    margin: 0;
  }
  button {
    display: grid;
    align-content: space-between;
    border-top: 5px solid var(--colour);
    text-align: left;
    font-size: 12.5px;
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
