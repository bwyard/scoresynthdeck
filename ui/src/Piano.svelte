<script lang="ts">
  import { letter } from './keyboard';
  import { pianoKeys } from './notes';
  import { PIANO } from './parts';
  import type { Session } from './session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const KEY_COUNT = 25;
  const keys = $derived(pianoKeys(session.lowest, KEY_COUNT));
  const whites = $derived(keys.filter((key) => !key.isBlack).length);
  const finger = (event: PointerEvent) => `p${String(event.pointerId)}`;
</script>

<section>
  <button aria-label="Octave down" onclick={session.commands.octaveDown}>−<br /><kbd>Z</kbd></button
  >
  <div class="piano" style:--whites={whites}>
    {#each keys as { note, isBlack, whitesBefore } (note)}
      <button
        class={[isBlack ? 'black' : 'white', { lit: session.lights.isLit(PIANO, note) }]}
        style:--at={whitesBefore}
        aria-label="Note {note}"
        tabindex="-1"
        onpointerdown={(event) => {
          event.currentTarget.releasePointerCapture(event.pointerId);
          session.hitKey(finger(event), note);
        }}
        onpointerenter={(event) => {
          session.slide(finger(event), note);
        }}>{letter(note - session.lowest)}</button
      >
    {/each}
  </div>
  <button aria-label="Octave up" onclick={session.commands.octaveUp}>+<br /><kbd>X</kbd></button>
</section>

<style>
  section {
    display: grid;
    grid-template-columns: 44px 1fr 44px;
    gap: 0.6rem;
  }
  .piano {
    position: relative;
    height: 124px;
    touch-action: none;
  }
  .piano button {
    position: absolute;
    display: grid;
    place-content: end center;
    padding: 0 0 0.4rem;
    font-size: 0.8rem;
    touch-action: none;
  }
  .piano .white {
    left: calc(100% / var(--whites) * var(--at));
    width: calc(100% / var(--whites) - 3px);
    height: 100%;
    background: #f3efe6;
    color: #4a4453;
  }
  .piano .black {
    left: calc(100% / var(--whites) * (var(--at) - 0.3));
    width: calc(60% / var(--whites));
    height: 60%;
    z-index: 1;
    background: #1a181e;
  }
  .piano .lit {
    background: var(--accent);
    color: var(--on-accent);
  }
</style>
