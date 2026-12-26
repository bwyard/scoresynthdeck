<script lang="ts">
  import Layers from '../glyphs/Layers.svelte';
  import NotesPlayed from '../glyphs/NotesPlayed.svelte';
  import { placeText } from '../song';
  import { soundPath } from '../paths';
  import type { Session } from '../session.svelte';

  import Wave from '../sparks/Wave.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { tape } = $derived(session);

  const path = $derived(soundPath(session));

  const recording = $derived(tape.listening ? '● MIC ' : tape.recording ? '● REC ' : '');
  const place = $derived(placeText(tape.step, tape.song.bars));
</script>

<div class="screen">
  <div class="line">
    <span>{path.slice(0, 2).join(' › ')}{session.isChanged ? ' › changed' : ''}</span>
    <span class={{ hot: recording }}>{recording}{place}</span>
  </div>
  <div class="names">
    <strong>{session.nameFor(session.selected) ?? '...'}</strong>
    <NotesPlayed lights={session.lights} />
  </div>
  <div class="beside">
    <span>◀ {session.beside?.[0] ?? ''}</span><span>{session.beside?.[1] ?? ''} ▶</span>
  </div>
  <Wave wave={session.wave} />
  <Layers
    layers={tape.song.layers}
    onmute={(layer, muted) => tape.edit({ kind: 'mute', layer, muted })}
  />
  <div class="message" role="status">{session.message}</div>
</div>

<style>
  .screen {
    display: grid;
    grid-template-rows: auto auto auto 1fr auto auto;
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
  /* Where Previous and Next go. */
  .beside {
    display: flex;
    gap: 1.5rem;
    font-size: 0.75rem;
    opacity: 0.65;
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
  .hot {
    color: #ff8080;
  }
  .message {
    font-size: 0.8rem;
    min-height: 1.3em;
  }
</style>
