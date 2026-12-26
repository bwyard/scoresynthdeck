<script lang="ts">
  import type { Session } from '../../session.svelte';

  import Button from '../../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { tape } = $derived(session);
  const songsOpen = $derived(session.side === 'songs');
</script>

<Button title="Empties the song. Undo brings it back" note="empty song" onclick={tape.clear}
  >New</Button
>
<Button title="Makes a sound file of the song" note="sound file" onclick={session.commands.save}
  >Save</Button
>
<Button
  title="Opens a song you saved"
  note={songsOpen ? 'close' : 'open one'}
  isOn={songsOpen}
  aria-expanded={songsOpen}
  onclick={session.commands.songs}>Songs</Button
>
