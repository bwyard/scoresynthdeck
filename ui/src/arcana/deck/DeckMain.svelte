<script lang="ts">
  import type { Session } from '../../session.svelte';
  import Screen from '../../sigils/Screen.svelte';
  import Button from '../../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

<div>
  <Screen {session} />
  <footer>
    <p role="status">{session.message}</p>
    <Button
      isOn={session.isShaping}
      aria-pressed={session.isShaping}
      onclick={session.toggleShaping}>Shape</Button
    >
    <Button onclick={session.commands.theremin}>Theremin</Button>
    <!-- The microphone has no button of its own beside the screen. -->
    <Button
      isRecording={session.tape.listening}
      aria-pressed={session.tape.listening}
      onclick={session.commands.microphone}>Microphone</Button
    >
  </footer>
</div>

<style>
  div {
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto;
    gap: 0.4rem;
    min-height: 0;
  }
  footer {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto auto;
    align-items: center;
    gap: 0.6rem;
  }
  p {
    margin: 0;
  }
</style>
