<script lang="ts">
  import type { Session } from './session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { tape } = $derived(session);
  const songsOpen = $derived(session.side === 'songs');
</script>

<button title="Empties the song. Undo brings it back" onclick={tape.clear}>New</button>
<button title="Makes a sound file of the song" onclick={session.commands.save}>Save</button>
<button class={{ on: songsOpen }} aria-expanded={songsOpen} onclick={session.commands.songs}>
  Songs
</button>

<style>
  button {
    flex: 1 1 auto;
  }
</style>
