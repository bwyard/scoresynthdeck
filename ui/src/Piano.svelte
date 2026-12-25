<script lang="ts">
  import { isBlack, letter } from './deck';

  type Props = {
    lowest: number;
    count: number;
    isLit: (note: number) => boolean;
    onpress: (by: string, note: number) => void;
    /** A finger or mouse came onto this key, pressed or not. */
    onslide: (by: string, note: number) => void;
    onoctave: (by: number) => void;
  };
  const { lowest, count, isLit, onpress, onslide, onoctave }: Props = $props();

  const notes = $derived(Array.from({ length: count }, (_, at) => lowest + at));
  const whites = $derived(notes.filter((note) => !isBlack(note)));
</script>

<section>
  <button aria-label="Octave down" onclick={() => onoctave(-1)}>−<br /><kbd>Z</kbd></button>
  <div class="piano" style:--whites={whites.length}>
    {#each notes as note (note)}
      <button
        class={[isBlack(note) ? 'black' : 'white', { lit: isLit(note) }]}
        style:--at={whites.filter((white) => white < note).length}
        aria-label="Note {note}"
        tabindex="-1"
        onpointerdown={(event) => {
          event.currentTarget.releasePointerCapture(event.pointerId);
          onpress(`p${event.pointerId}`, note);
        }}
        onpointerenter={(event) => onslide(`p${event.pointerId}`, note)}>{letter(note - lowest)}</button
      >
    {/each}
  </div>
  <button aria-label="Octave up" onclick={() => onoctave(1)}>+<br /><kbd>X</kbd></button>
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
    color: #1c1206;
  }
</style>
