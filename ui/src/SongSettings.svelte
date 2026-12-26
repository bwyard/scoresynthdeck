<script lang="ts">
  import NumberBox from './NumberBox.svelte';
  import { barsText, LOOPS, TEMPO } from './song';
  import type { Tape } from './tape.svelte';

  type Props = { tape: Tape };
  const { tape }: Props = $props();

  const setTempo = (tempo: number) => tape.edit({ kind: 'tempo', tempo });
</script>

<div>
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
  <input
    type="range"
    aria-label="Speed"
    min={TEMPO.least}
    max={TEMPO.most}
    value={tape.song.tempo}
    onkeydown={(event) => {
      if (event.key.startsWith('Arrow')) event.stopPropagation();
    }}
    oninput={(event) => setTempo(event.currentTarget.valueAsNumber)}
  />
</div>
<label>
  Loop
  <select
    aria-label="Loop"
    value={tape.song.bars}
    onchange={(event) => tape.edit({ kind: 'bars', bars: Number(event.currentTarget.value) })}
  >
    {#each LOOPS as bars (bars)}
      <option value={bars}>{barsText(bars)}</option>
    {/each}
  </select>
</label>

<style>
  div,
  label {
    display: grid;
    gap: 0.25rem;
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
