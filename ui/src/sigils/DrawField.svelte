<script lang="ts">
  import { onDestroy } from 'svelte';
  import type { Drawing } from '../drawing.svelte';
  import { lengthOf, penIn, type Place } from '../drawing';
  import Curve from '../glyphs/Curve.svelte';
  import { noteName } from '../notes';
  import { placeIn, sizeOf } from '../pointing';
  import { STEPS } from '../song';
  import type { Tape } from '../tape.svelte';
  import { MARKS, placeOfNote, REACH } from '../theremin';

  type Props = { drawing: Drawing; tape: Tape };
  const { drawing, tape }: Props = $props();
  type Pointer = PointerEvent & { currentTarget: HTMLElement };

  const BEATS = 4;
  const length = $derived(lengthOf(tape.song));
  const beats = $derived(Array.from({ length: tape.song.bars * BEATS }, (_, beat) => beat));
  const playing = $derived(
    tape.step === null || tape.step < 0 ? undefined : tape.step / (tape.song.bars * STEPS),
  );
  const percent = (part: number) => `${String(part * 100)}%`;

  let width = $state(0);
  let height = $state(0);
  let finger: number | undefined;
  /** Everywhere the pointer was since the last event. Not every browser tells about each place. */
  const placesIn = (event: Pointer): readonly Place[] => {
    const { right, down } = placeIn(event);
    const box = sizeOf(event.currentTarget);
    const all = (event as Partial<PointerEvent>).getCoalescedEvents?.call(event) ?? [];
    return (all.length > 0 ? all : [event]).map(({ clientX, clientY }) => ({
      right: right + (clientX - event.clientX) / box.width,
      up: 1 - down - (clientY - event.clientY) / box.height,
    }));
  };
  /** The back of a pen counts as a button too, so this is only about a mouse. */
  const isOtherButton = ({ pointerType, button }: Pointer) =>
    pointerType === 'mouse' && button !== 0;
  const down = (event: Pointer) => {
    // With a pen in one hand, the other hand must not draw too.
    if (finger !== undefined || isOtherButton(event)) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    finger = event.pointerId;
    drawing.begin(placesIn(event).slice(-1), penIn(event, drawing.told));
  };
  const move = (event: Pointer) => {
    if (event.pointerId === finger) drawing.move(placesIn(event), penIn(event, drawing.told));
  };
  const lift = (event: Pointer) => {
    if (event.pointerId !== finger) return;
    finger = undefined;
    void drawing.end();
  };
  const forget = () => {
    if (finger === undefined) return;
    finger = undefined;
    drawing.cancel();
  };
  /** Every pointer tells about this, also a hand that rests on the screen. */
  const cancel = (event: Pointer) => {
    if (event.pointerId === finger) forget();
  };
  onDestroy(forget);
</script>

<button
  type="button"
  aria-label="Draw for the theremin here"
  bind:clientWidth={width}
  bind:clientHeight={height}
  style:--row={percent(1 / (REACH.most - REACH.least))}
  onpointerdown={down}
  onpointermove={move}
  onpointerup={lift}
  onpointercancel={cancel}
  onlostpointercapture={cancel}
>
  {#each beats as beat (beat)}
    <span class={['beat', { bar: beat % BEATS === 0 }]} style:left={percent(beat / beats.length)}
    ></span>
  {/each}
  {#each MARKS.slice(0, -1) as note (note)}
    <span class="note" style:bottom={percent(placeOfNote(note))}>{noteName(note)}</span>
  {/each}
  <svg aria-hidden="true">
    {#each drawing.lines as line (line)}
      <Curve {line} {length} {width} {height} />
    {/each}
    <Curve line={drawing.stroke} {length} {width} {height} isNew />
  </svg>
  {#if drawing.rubbed}
    <span
      class="rubbed"
      style:left={percent(drawing.rubbed.from)}
      style:right={percent(1 - drawing.rubbed.to)}
    ></span>
  {/if}
  {#if playing !== undefined}<span class="now" style:left={percent(playing)}></span>{/if}
</button>

<style>
  button {
    position: relative;
    overflow: hidden;
    padding: 0;
    color: #a5f0cd;
    background:
      linear-gradient(#ffffff12 1px, transparent 1px) 0 0 / 100% var(--row),
      linear-gradient(#17352a, #0b1512);
    touch-action: none;
    cursor: crosshair;
  }
  /* So that the place of a pen is always counted from the corner of the button. */
  button > * {
    position: absolute;
    pointer-events: none;
  }
  svg {
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .beat {
    top: 0;
    bottom: 0;
    border-left: 1px solid #2f6b5566;
  }
  .bar {
    border-left: 2px solid #2f6b55;
  }
  .note {
    left: 0;
    right: 0;
    padding: 0 0.4rem;
    border-bottom: 2px solid #2f6b55;
    font-size: 1rem;
    line-height: 1.1;
    text-align: left;
  }
  .rubbed {
    top: 0;
    bottom: 0;
    background: #ff9d5c55;
  }
  .now {
    top: 0;
    bottom: 0;
    border-left: 3px solid var(--accent);
  }
</style>
