<script lang="ts">
  import type { Session } from '../../session.svelte';
  import Screen from '../../sigils/Screen.svelte';
  import Button from '../../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

<div>
  <Screen {session} />
  <!-- The microphone has no button of its own beside the screen. -->
  <Button
    isRecording={session.tape.listening}
    aria-pressed={session.tape.listening}
    onclick={session.commands.microphone}>Microphone</Button
  >
</div>

<style>
  div {
    display: grid;
    grid-template-rows: minmax(0, 1fr) 42px;
    gap: 0.4rem;
    min-height: 0;
  }
  div > :global(button) {
    justify-self: end;
    min-width: 9rem;
  }
</style>
