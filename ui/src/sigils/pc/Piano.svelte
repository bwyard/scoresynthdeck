<script lang="ts">
  import { letter } from '../../keyboard';
  import { KEY_COUNT, noteName, pianoKeys, shortName } from '../../notes';
  import { colourOf } from '../../parts';
  import { finger } from '../../pointing';
  import type { Session } from '../../session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const keys = $derived(pianoKeys(session.lowest, KEY_COUNT));
  const isForRow = $derived(session.side === 'beat' || session.side === 'grid');
  const whites = $derived(keys.filter((key) => !key.isBlack).length);
</script>

<section>
  <button type="button" aria-label="Octave down" onclick={session.commands.octaveDown}
    >−<small>Lower</small><kbd>Z</kbd></button
  >
  <!-- On these pages the keys play the chosen row, and light up in its colour. -->
  <div
    class="piano"
    style:--whites={whites}
    style:--lit={isForRow ? colourOf(session.keysPart) : undefined}
  >
    {#each keys as { note, isBlack, whitesBefore } (note)}
      <button
        type="button"
        class={[isBlack ? 'black' : 'white', { lit: session.lights.isLit(session.keysPart, note) }]}
        style:--at={whitesBefore}
        aria-label="Note {note}"
        tabindex="-1"
        onpointerdown={(event) => {
          event.currentTarget.releasePointerCapture(event.pointerId);
          session.hitKey(finger(event), note);
        }}
        onpointerenter={(event) => {
          session.slide(finger(event), note);
        }}
        ><span>{letter(note - session.lowest)}</span><b
          >{isBlack ? shortName(note) : noteName(note)}</b
        ></button
      >
    {/each}
  </div>
  <button type="button" aria-label="Octave up" onclick={session.commands.octaveUp}
    >+<small>Higher</small><kbd>X</kbd></button
  >
</section>

<style>
  section {
    display: grid;
    grid-template-columns: 44px 1fr 44px;
    gap: 9.6px;
  }
  section > button {
    padding-inline: 0;
  }
  small {
    display: block;
    font-size: 10.9px;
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
    padding: 0 0 6.4px;
    justify-items: center;
    font-size: 12.8px;
    line-height: 1.25;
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
    background: var(--lit, var(--accent));
    color: var(--on-accent);
  }
</style>
