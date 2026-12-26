<script lang="ts">
  import NotesPlayed from './NotesPlayed.svelte';
  import { placeText } from './song';
  import { partName } from './parts';
  import type { Session } from './session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { tape, wave } = $derived(session);

  const MIDDLE = 20;
  const points = $derived(
    wave.map((x, at) => `${String((at * 100) / wave.length)},${String(MIDDLE - x * 19)}`).join(' '),
  );
  const recording = $derived(tape.listening ? '● MIC ' : tape.recording ? '● REC ' : '');
  const place = $derived(placeText(tape.step, tape.song.bars));
</script>

<div class="screen">
  <div class="line">
    <span>{partName(session.selected).toUpperCase()}</span>
    <span class={{ hot: recording }}>{recording}{place}</span>
  </div>
  <div class="names">
    <strong>{session.nameOf(session.part) ?? '...'}</strong>
    <NotesPlayed lights={session.lights} />
  </div>
  <div class="wave">
    <svg viewBox="0 0 100 40" preserveAspectRatio="none" aria-hidden="true"
      ><polyline {points} /></svg
    >
  </div>
  <div class="layers">
    {#each tape.song.layers as layer, at (at)}
      <button
        class={{ muted: layer.muted }}
        aria-pressed={!layer.muted}
        title={layer.muted ? 'Turn this layer on' : 'Turn this layer off'}
        onclick={() => tape.edit({ kind: 'mute', layer: at, muted: !layer.muted })}
      >
        {at + 1}
        {layer.sounds.join(', ')}
      </button>
    {:else}
      <span>No layers yet. Press Record and play, or sing into the Microphone.</span>
    {/each}
  </div>
  <div class="message" role="status">{session.message}</div>
</div>

<style>
  .screen {
    display: grid;
    grid-template-rows: auto auto 1fr auto auto;
    grid-template-columns: minmax(0, 1fr);
    gap: 0.35rem;
    min-height: 0;
    background: #0c1412;
    color: #9ff2cf;
    border: 3px solid #100e13;
    border-radius: 12px;
    padding: 0.7rem 1.1rem;
    font-family: ui-monospace, Consolas, monospace;
  }
  .line {
    display: flex;
    justify-content: space-between;
    white-space: pre;
  }
  .names {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 1rem;
    white-space: nowrap;
  }
  strong {
    font-size: 1.9rem;
    line-height: 1.1;
  }
  .wave {
    position: relative;
    min-height: 0;
  }
  /* Out of the flow, because WebKit otherwise makes it as tall as its own proportions ask. */
  svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  polyline {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    vector-effect: non-scaling-stroke;
  }
  .hot {
    color: #ff8080;
  }
  .layers {
    display: flex;
    gap: 0.4rem;
    overflow-x: auto;
    min-height: 1.9rem;
    align-items: center;
    font-size: 0.8rem;
  }
  .layers button {
    flex: none;
    font: inherit;
    color: #0c1412;
    background: #9ff2cf;
    border: 1px solid #9ff2cf;
    border-radius: 5px;
    padding: 0.2rem 0.5rem;
  }
  .layers .muted {
    color: #9ff2cf;
    background: none;
    text-decoration: line-through;
  }
  .message {
    font-size: 0.8rem;
    min-height: 1.3em;
  }
</style>
