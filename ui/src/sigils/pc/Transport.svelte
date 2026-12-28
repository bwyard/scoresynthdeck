<script lang="ts">
  import type { Session } from '../../session.svelte';
  import LoopChoice from './LoopChoice.svelte';
  import SongFiles from './SongFiles.svelte';
  import SongSettings from '../SongSettings.svelte';

  import Button from '../../sparks/Button.svelte';

  const TITLES = {
    part: 'Plays the song round and round',
    whole: 'Plays the whole song once',
    change: 'Plays the end of this part and the begin of the next one, round and round',
  };
  type Props = { session: Session };
  const { session }: Props = $props();
  /** The same as the keys and the real buttons do. */
  const { tape, commands } = $derived(session);
</script>

<section>
  <Button
    title={TITLES[tape.plays]}
    note={tape.playing ? 'playing now' : 'the song'}
    isOn={tape.playing}
    onclick={commands.play}
  >
    {tape.playing ? 'Stop' : 'Play'} <kbd>Space</kbd>
  </Button>
  <Button
    title="Records what you play"
    note={tape.recording ? 'and keep it' : 'what you play'}
    isRecording={tape.recording}
    onclick={commands.record}
  >
    {tape.recording ? 'Finish' : 'Record'} <kbd>R</kbd>
  </Button>
  <Button
    title="Records what the microphone hears"
    note={tape.listening ? 'and keep it' : 'your voice'}
    isRecording={tape.listening}
    onclick={commands.microphone}
  >
    {tape.listening ? 'Finish' : 'Microphone'} <kbd>M</kbd>
  </Button>
  <Button
    title="Ticks along to keep you in time"
    note={tape.clicking ? 'on' : 'off'}
    isOn={tape.clicking}
    aria-pressed={tape.clicking}
    onclick={commands.click}
  >
    Click
  </Button>
  <SongSettings {tape} />
  <LoopChoice {tape} />
  <Button
    title="Takes back the last change"
    note="last change"
    disabled={!session.canUndo}
    onclick={commands.undo}>Undo</Button
  >
  <SongFiles {session} />
</section>

<style>
  section {
    display: flex;
    gap: 8px;
    align-items: stretch;
  }
  section > :global(button) {
    flex: 1 1 auto;
  }
</style>
