<script lang="ts">
  import { onDestroy } from 'svelte';
  import Where from '../../glyphs/Where.svelte';
  import { noteName } from '../../notes';
  import type { Session } from '../../session.svelte';
  import { type Hand, MARKS, noteAt, placeOfNote } from '../../theremin';

  type Props = { session: Session };
  const { session }: Props = $props();

  let hand = $state.raw<Hand | undefined>();
  let finger: number | undefined;
  const percent = (part: number) => `${String(part * 100)}%`;

  const move = (event: PointerEvent & { currentTarget: HTMLElement }) => {
    if (event.pointerId !== finger) return;
    const { offsetWidth, offsetHeight } = event.currentTarget;
    hand = { right: event.offsetX / offsetWidth, up: 1 - event.offsetY / offsetHeight };
    session.theremin(hand);
  };
  const letGo = () => {
    if (!hand) return;
    finger = undefined;
    hand = undefined;
    session.theremin(undefined);
  };
  onDestroy(letGo);
</script>

<div class="page">
  <Where
    message={session.message}
    path={['Theremin']}
    next="Slide: right is higher, up is louder"
  />
  <button
    type="button"
    aria-label="Play the theremin here"
    onpointerdown={(event) => {
      event.currentTarget.setPointerCapture(event.pointerId);
      finger = event.pointerId;
      move(event);
    }}
    onpointermove={move}
    onpointerup={letGo}
    onpointercancel={letGo}
    onlostpointercapture={letGo}
  >
    {#each MARKS.slice(0, -1) as note (note)}
      <span class="mark" style:left={percent(placeOfNote(note))}>{noteName(note)}</span>
    {/each}
    {#if hand}
      <strong>{noteName(Math.round(noteAt(hand)))}</strong>
      <i style:left={percent(hand.right)} style:top={percent(1 - hand.up)}></i>
    {/if}
  </button>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.5rem;
  }
  button {
    position: relative;
    overflow: hidden;
    padding: 0;
    color: #a5f0cd;
    background: linear-gradient(#17352a, #0b1512);
    touch-action: none;
  }
  /* So that the place of a finger is always counted from the corner of the button. */
  button > * {
    position: absolute;
    pointer-events: none;
  }
  .mark {
    top: 0;
    bottom: 0;
    padding: 0.3rem 0.4rem;
    border-left: 2px solid #2f6b55;
    font-size: 1rem;
  }
  strong {
    top: 0.5rem;
    right: 0.8rem;
    font-size: 2rem;
  }
  i {
    width: 34px;
    height: 34px;
    margin: -17px;
    background: var(--accent);
    border-radius: 50%;
  }
</style>
