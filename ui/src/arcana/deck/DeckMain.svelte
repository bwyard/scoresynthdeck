<script lang="ts">
  import type { Session } from '../../session.svelte';
  import LoopRow from '../../sigils/LoopRow.svelte';
  import Screen from '../../sigils/Screen.svelte';
  import Button from '../../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const isMoving = $derived(session.turning === 'move');
  const isShaping = $derived(isMoving || session.turning === 'shape');
  const isEffects = $derived(session.turning === 'effects');
</script>

<div>
  <Screen {session} />
  <footer role="group" aria-label="Bottom bar">
    <div class="news">
      <p role="status" class={{ state: session.stage.text || session.looping.isNew }}>
        {#if session.stage.text}<b>{session.stage.text}.</b>{/if}
        {session.stage.after(session.message)}
      </p>
      {#if isEffects}
        <Button onclick={() => session.show('mixer')}>Mixer</Button>
      {/if}
    </div>
    {#if session.looping.isNew}<LoopRow {session} />{/if}
    <!-- Two pages behind one button, and its name says which one it is. -->
    <Button isOn={isShaping} aria-pressed={isShaping} onclick={session.nextShaping}
      >{isMoving ? 'Move' : 'Shape'}</Button
    >
    <Button isOn={isEffects} aria-pressed={isEffects} onclick={session.toggleEffects}
      >Song effects</Button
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
  div:not(.news) {
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto;
    gap: 0.4rem;
    min-height: 0;
  }
  .news {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.6rem;
  }
  footer {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-auto-flow: column;
    grid-auto-columns: auto;
    align-items: center;
    gap: 0.6rem;
  }
  p {
    margin: 0;
  }
  /* Three lines are no higher than a button then, so nothing moves. */
  .state {
    font-size: 0.85rem;
    line-height: 1.15;
  }
</style>
