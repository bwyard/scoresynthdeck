<script lang="ts">
  import { barsText, LOOPS } from '../../song';
  import ChoiceBox from '../../sparks/ChoiceBox.svelte';
  import type { Tape } from '../../tape.svelte';

  type Props = { tape: Tape };
  const { tape }: Props = $props();
  const choices = LOOPS.map((bars) => ({ name: barsText(bars) }));
</script>

<div>
  <span>Loop</span>
  <ChoiceBox
    label="Loop"
    {choices}
    at={LOOPS.indexOf(tape.song.bars)}
    onchange={(at) => tape.edit({ kind: 'bars', bars: LOOPS[at] ?? tape.song.bars })}
  />
</div>

<style>
  div {
    display: grid;
    gap: 0.25rem;
    font-size: 0.75rem;
    align-content: center;
  }
</style>
