<script lang="ts">
  import type { Layer } from '../types/Layer';

  type Props = { layers: readonly Layer[]; onmute: (layer: number, muted: boolean) => void };
  const { layers, onmute }: Props = $props();
</script>

<div>
  {#each layers as layer, at (at)}
    <button
      type="button"
      class={{ muted: layer.muted }}
      aria-pressed={!layer.muted}
      title={layer.muted ? 'Turn this layer on' : 'Turn this layer off'}
      onclick={() => {
        onmute(at, !layer.muted);
      }}
    >
      {at + 1}
      {layer.sounds.join(', ')}
    </button>
  {:else}
    <span>No layers yet. Press Record and play, or sing into the Microphone.</span>
  {/each}
</div>

<style>
  div {
    display: flex;
    gap: 0.4rem;
    overflow-x: auto;
    min-height: 1.9rem;
    align-items: center;
    font-size: 0.8rem;
  }
  button {
    flex: none;
    font: inherit;
    color: #0c1412;
    background: #9ff2cf;
    border: 1px solid #9ff2cf;
    border-radius: 5px;
    padding: 0.2rem 0.5rem;
  }
  .muted {
    color: #9ff2cf;
    background: none;
    text-decoration: line-through;
  }
</style>
