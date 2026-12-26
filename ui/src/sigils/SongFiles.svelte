<script lang="ts">
  import type { Session } from '../session.svelte';

  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { tape } = $derived(session);
  const songsOpen = $derived(session.side === 'songs');
</script>

<Button title="Empties the song. Undo brings it back" onclick={tape.clear}>New</Button>
<Button title="Makes a sound file of the song" onclick={session.commands.save}>Save</Button>
<Button isOn={songsOpen} aria-expanded={songsOpen} onclick={session.commands.songs}>Songs</Button>
