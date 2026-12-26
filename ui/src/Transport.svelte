<script lang="ts">
  import type { Session } from './session.svelte';
  import SongFiles from './SongFiles.svelte';
  import SongSettings from './SongSettings.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { tape } = $derived(session);
</script>

<section>
  <button
    type="button"
    title="Plays the song round and round"
    class={{ on: tape.playing }}
    onclick={tape.togglePlay}
  >
    {tape.playing ? 'Stop' : 'Play'} <kbd>Space</kbd>
  </button>
  <button
    type="button"
    title="Records what you play"
    class={{ rec: tape.recording }}
    onclick={tape.toggleRecord}
  >
    {tape.recording ? 'Finish' : 'Record'} <kbd>R</kbd>
  </button>
  <button
    type="button"
    title="Records what the microphone hears"
    class={{ rec: tape.listening }}
    onclick={tape.toggleMicrophone}
  >
    {tape.listening ? 'Finish' : 'Microphone'} <kbd>M</kbd>
  </button>
  <button
    type="button"
    title="Ticks along to keep you in time"
    class={{ on: tape.clicking }}
    aria-pressed={tape.clicking}
    onclick={tape.toggleClick}
  >
    Click
  </button>
  <SongSettings {tape} />
  <button
    type="button"
    title="Takes back the last change"
    disabled={!tape.song.canUndo}
    onclick={tape.undo}>Undo</button
  >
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
