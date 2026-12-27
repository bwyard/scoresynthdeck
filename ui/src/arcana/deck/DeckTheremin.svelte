<script lang="ts">
  import { partText } from '../../arranging';
  import Where from '../../glyphs/Where.svelte';
  import type { Session } from '../../session.svelte';
  import DrawField from '../../sigils/DrawField.svelte';
  import PlayField from '../../sigils/PlayField.svelte';
  import Button from '../../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const drawing = $derived(session.drawing);
</script>

<div>
  <Where
    message={session.message}
    path={drawing.isOn ? ['Theremin', 'Draw', partText(session.tape.song)] : ['Theremin']}
    next={drawing.isOn ? 'Right is later, up is higher' : 'Slide: right is higher, up is louder'}
  >
    {#if drawing.isOn}
      <Button
        size="tight"
        isOn={drawing.toNotes}
        aria-pressed={drawing.toNotes}
        onclick={drawing.togglePull}>To notes</Button
      >
      <Button
        size="tight"
        isOn={drawing.isErasing}
        aria-pressed={drawing.isErasing}
        onclick={drawing.toggleErasing}>Erase</Button
      >
      <Button size="tight" disabled={drawing.lines.length === 0} onclick={drawing.clear}
        >Clear</Button
      >
    {/if}
    <Button size="tight" isOn={drawing.isOn} aria-pressed={drawing.isOn} onclick={drawing.toggle}
      >Draw</Button
    >
  </Where>
  {#if drawing.isOn}
    <DrawField {drawing} tape={session.tape} />
  {:else}
    <PlayField {session} />
  {/if}
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.4rem;
  }
</style>
