<script lang="ts">
  import { isArranged } from '../arranging';
  import Slope from '../glyphs/Slope.svelte';
  import Turner from '../glyphs/Turner.svelte';
  import { volumeText } from '../layering.svelte';
  import type { Session } from '../session.svelte';
  import { barsText } from '../song';
  import Button from '../sparks/Button.svelte';
  import LoopButton from './LoopButton.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { layering, tape } = $derived(session);
  const { row } = $derived(layering);
  const sweep = $derived(tape.song.layers[row?.layer ?? -1]?.sweep);
  const canBeEverywhere = $derived(session.shows('As loud in all parts') && isArranged(tape.song));
  const canMove = $derived(session.shows('Slow move'));
  const howToRemake = $derived.by(() => {
    if (!canMove) return 'turn the same knob again while you record';
    return `make it again: ${sweep?.sound ? `pick ${sweep.sound}` : 'pick any layer'}, then Slow move`;
  });
</script>

<div class="change" role="group" aria-label="Change this layer">
  {#if row}
    {#if sweep}
      <Slope {...sweep} />
      <small>To change it, {howToRemake}.</small>
    {:else}
      <Turner
        name="How loud"
        text={volumeText(row.volume)}
        less="Softer"
        more="Louder"
        onturn={layering.louder}
      />
      {#if canBeEverywhere}
        <Button onclick={layering.everywhere}>As loud in all parts</Button>
      {/if}
    {/if}
    {#if row.isMove && layering.canBeShorter}
      <Turner
        name=""
        label="Length"
        text={barsText(row.bars)}
        less="Shorter"
        more="Longer"
        onturn={layering.longerBy}
      />
    {/if}
    {#if layering.loop}<LoopButton looping={session.looping} of="layer" />{/if}
    {#if !row.isMove}
      <Button onclick={() => session.show('pull')}>Quantize</Button>
    {/if}
    {#if layering.canSplit}
      <Button onclick={layering.split}>Split by sound</Button>
    {/if}
    {#if canMove || row.layer !== null}
      <div class="pair">
        {#if canMove && !row.isMove}
          <Button onclick={() => session.show('sweep')}>Slow move</Button>
        {/if}
        {#if row.layer !== null}
          <Button onclick={layering.remove}>Take this layer out</Button>
        {/if}
      </div>
    {/if}
  {/if}
</div>

<style>
  .change {
    display: grid;
    align-content: start;
    gap: 0.4em;
    min-height: 0;
    overflow-y: auto;
    /* Room for the line around the button that the arrows are at. */
    padding: 0.3em;
    margin: -0.3em;
  }
  .pair {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: auto;
    gap: 0.4em;
  }
</style>
