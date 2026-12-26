<script lang="ts">
  import ChoiceBox from '../sparks/ChoiceBox.svelte';
  import NumberBox from '../sparks/NumberBox.svelte';
  import RangeBox from '../sparks/RangeBox.svelte';
  import { barsText, LOOPS, TEMPO } from '../song';
  import type { Tape } from '../tape.svelte';

  type Props = { tape: Tape };
  const { tape }: Props = $props();

  const choices = LOOPS.map((bars) => ({ name: barsText(bars) }));
  const setTempo = (tempo: number) => tape.edit({ kind: 'tempo', tempo });
</script>

<div class="speed">
  <span>
    Speed
    <NumberBox
      label="Speed"
      value={Math.round(tape.song.tempo)}
      least={TEMPO.least}
      most={TEMPO.most}
      onchange={setTempo}
    />
  </span>
  <RangeBox
    label="Speed"
    value={tape.song.tempo}
    least={TEMPO.least}
    most={TEMPO.most}
    onchange={setTempo}
  />
</div>
<div class="loop">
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
  /* In one line on the small screen, with words that can be read there. */
  :global(.device) div {
    grid-auto-flow: column;
    align-items: center;
    gap: 0.6rem;
    font-size: 1rem;
  }
  .speed > :global(input[type='range']) {
    width: 110px;
  }
  .loop > :global(select) {
    padding: 0.1rem 0.4rem;
  }
</style>
