<script lang="ts">
  import type { Song } from './deck';

  type Props = {
    title: string;
    sound: string;
    song: Song;
    step: number | null;
    recording: boolean;
    message: string;
    wave: number[];
    onmute: (layer: number, muted: boolean) => void;
  };
  const { title, sound, song, step, recording, message, wave, onmute }: Props = $props();

  const path = $derived(wave.map((x, at) => `${(at * 100) / wave.length},${20 - x * 19}`).join(' '));
  const where = $derived.by(() => {
    if (step === null) return 'Stopped';
    if (step < 0) return `Get ready ${Math.floor((step + 16) / 4) + 1}`;
    return `Bar ${Math.floor(step / 16) + 1} of ${song.bars}  Beat ${Math.floor((step % 16) / 4) + 1}`;
  });
</script>

<div class="screen">
  <div class="line">
    <span>{title}</span>
    <span class={{ hot: recording }}>{recording ? '● REC ' : ''}{where}</span>
  </div>
  <strong>{sound}</strong>
  <svg viewBox="0 0 100 40" preserveAspectRatio="none" aria-hidden="true"><polyline points={path} /></svg>
  <div class="layers">
    {#each song.layers as layer, at (at)}
      <button
        class={{ muted: layer.muted }}
        aria-pressed={!layer.muted}
        title={layer.muted ? 'Turn this layer on' : 'Turn this layer off'}
        onclick={() => onmute(at, !layer.muted)}
      >
        {at + 1} {layer.sounds.join(', ')}
      </button>
    {:else}
      <span>No layers yet. Press Record and play.</span>
    {/each}
  </div>
  <div class="message" role="status">{message}</div>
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
  strong {
    font-size: 1.9rem;
    line-height: 1.1;
  }
  svg {
    display: block;
    width: 100%;
    height: 100%;
    min-height: 0;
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
