<script lang="ts">
  import RangeBox from '../sparks/RangeBox.svelte';
  import type { Tape } from '../tape.svelte';

  type Props = { tape: Tape };
  const { tape }: Props = $props();

  const percent = $derived(Math.round(tape.song.swing * 100));
  const text = $derived(`${String(percent)} %`);
</script>

<div title="How late every second step is heard">
  Swing
  <b>{text}</b>
  <RangeBox
    label="Swing"
    value={percent}
    least={0}
    most={100}
    {text}
    onchange={(next) => tape.edit({ kind: 'swing', amount: next / 100 })}
  />
</div>

<style>
  div {
    display: flex;
    align-items: center;
    gap: 0.4em;
    white-space: nowrap;
  }
  /* As wide as it gets, so that the slider stays under the finger. */
  b {
    width: 3.7em;
    text-align: end;
  }
  div > :global(input) {
    width: 6.5em;
  }
</style>
