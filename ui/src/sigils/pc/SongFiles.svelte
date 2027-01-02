<script lang="ts">
  import type { Session } from '../../session.svelte';

  import Button from '../../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { tape } = $derived(session);
  const songsOpen = $derived(session.side === 'songs');
</script>

<Button title="Begins another song. This one stays in Songs" note="empty song" onclick={tape.begin}
  >New</Button
>
<Button title="Keeps this song in Songs" note="this song" onclick={session.commands.save}
  >Save</Button
>
<Button title="Makes a sound file of the song" note="sound file" onclick={tape.exportSound}
  >Export</Button
>
<Button
  title="Opens another song. This one stays in the list"
  note={songsOpen ? 'close' : 'open one'}
  isOn={songsOpen}
  aria-expanded={songsOpen}
  onclick={session.commands.songs}>Songs</Button
>
