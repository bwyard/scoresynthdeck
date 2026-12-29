<script lang="ts">
  import Boxes from '../glyphs/Boxes.svelte';
  import type { Session } from '../session.svelte';
  import { barsText, LOOPS } from '../song';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  /** Right after the first recording: one bar less or more. */
  const { session }: Props = $props();
  const { looping, tape } = $derived(session);
  const length = $derived(barsText(looping.boxes.count));
</script>

<div
  role="group"
  aria-label="Loop {length}"
  onpointerdown={() => {
    looping.touch(true);
  }}
  onpointerup={() => {
    looping.touch(false);
  }}
  onpointercancel={() => {
    looping.touch(false);
  }}
  onpointerleave={() => {
    looping.touch(false);
  }}
  onfocusin={() => {
    looping.point(true);
  }}
  onfocusout={() => {
    looping.point(false);
  }}
>
  <Button aria-label="Shorter loop" disabled={tape.song.bars === 1} onclick={() => looping.by(-1)}
    >−</Button
  >
  <span><Boxes boxes={looping.boxes} /><b>{length}</b></span>
  <Button
    aria-label="Longer loop"
    disabled={tape.song.bars === LOOPS.length}
    onclick={() => looping.by(1)}>+</Button
  >
</div>

<style>
  div {
    display: flex;
    align-items: center;
    gap: 0.4em;
  }
  div > :global(button) {
    min-width: 44px;
  }
  span {
    display: grid;
    justify-items: center;
    width: 4.2em;
    font-size: 0.85rem;
    line-height: 1.2;
  }
</style>
