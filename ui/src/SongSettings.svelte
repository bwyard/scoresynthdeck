<script lang="ts">
  import { barsText, LOOPS, TEMPO } from './song';
  import type { Tape } from './tape.svelte';

  type Props = { tape: Tape };
  const { tape }: Props = $props();
</script>

<label>
  Speed {tape.song.tempo}
  <input
    type="range"
    min={TEMPO.least}
    max={TEMPO.most}
    value={tape.song.tempo}
    onkeydown={(event) => {
      event.stopPropagation();
    }}
    oninput={(event) => tape.edit({ kind: 'tempo', tempo: event.currentTarget.valueAsNumber })}
  />
</label>
<label>
  Loop
  <select
    value={tape.song.bars}
    onchange={(event) => tape.edit({ kind: 'bars', bars: Number(event.currentTarget.value) })}
  >
    {#each LOOPS as bars (bars)}
      <option value={bars}>{barsText(bars)}</option>
    {/each}
  </select>
</label>

<style>
  label {
    display: grid;
    font-size: 0.75rem;
    align-content: center;
  }
  input {
    width: 110px;
    margin: 0;
    accent-color: var(--accent);
  }
  select {
    appearance: none;
    padding: 0.1rem 0.4rem;
    font: inherit;
    color: inherit;
    background: var(--button);
    border: 1px solid #6a6375;
    border-radius: 5px;
  }
</style>
