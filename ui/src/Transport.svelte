<script lang="ts">
  import type { Session } from './session.svelte';
  import SongFiles from './SongFiles.svelte';
  import SongSettings from './SongSettings.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { tape } = $derived(session);
</script>

<section>
  <button class={{ on: tape.playing }} onclick={tape.togglePlay}>
    {tape.playing ? 'Stop' : 'Play'} <kbd>Space</kbd>
  </button>
  <button class={{ rec: tape.recording }} onclick={tape.toggleRecord}>
    {tape.recording ? 'Finish' : 'Record'} <kbd>R</kbd>
  </button>
  <button class={{ on: tape.clicking }} aria-pressed={tape.clicking} onclick={tape.toggleClick}>
    Click
  </button>
  <SongSettings {tape} />
  <button disabled={!tape.song.canUndo} onclick={tape.undo}>Undo</button>
  <SongFiles {session} />
</section>

<style>
  section {
    display: flex;
    gap: 0.5rem;
    align-items: stretch;
  }
  button {
    flex: 1 1 auto;
  }
  .rec {
    background: #b52f2f;
  }
</style>
