<script lang="ts">
  import NumberBox from '../sparks/NumberBox.svelte';
  import RangeBox from '../sparks/RangeBox.svelte';
  import { TEMPO } from '../song';
  import type { Tape } from '../tape.svelte';

  type Props = { tape: Tape };
  const { tape }: Props = $props();

  const setTempo = (tempo: number) => tape.edit({ kind: 'tempo', tempo });
</script>

<div class="tempo">
  <span>
    Tempo
    <NumberBox
      label="Tempo"
      value={Math.round(tape.song.tempo)}
      least={TEMPO.least}
      most={TEMPO.most}
      onchange={setTempo}
    />
  </span>
  <RangeBox
    label="Tempo"
    value={tape.song.tempo}
    least={TEMPO.least}
    most={TEMPO.most}
    onchange={setTempo}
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
  .tempo > :global(input[type='range']) {
    width: 110px;
  }
</style>
