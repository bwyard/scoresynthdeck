<script lang="ts">
  import SettingsHead from './SettingsHead.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { stage, tape, commands } = $derived(session);
  const isAsked = (what: 'live' | 'lock') => stage.ending === what;
</script>

<div class="page">
  <SettingsHead {session} page="live" next="For when others listen" />
  <section aria-label="Playing live">
    <p>
      {#if isAsked('live')}
        What should happen to what you changed since you went live?
      {:else if stage.isLive}
        <b>You play live.</b> What you change is heard, and the saved song stays as it was.
      {:else}
        While you play live, nothing you change is saved. You choose at the end.
      {/if}
    </p>
    <!-- The first button does nothing when it is pressed twice by accident. -->
    {#if isAsked('live')}
      <Button onclick={stage.stay}>Stay live</Button>
      <Button onclick={() => stage.endLive(true)}>Keep the changes</Button>
      <Button onclick={() => stage.endLive(false)}>Back to the saved song</Button>
    {:else if stage.isLive}
      <Button
        isOn
        onclick={() => {
          stage.askToEnd('live');
        }}>Stop playing live</Button
      >
    {:else}
      <Button onclick={stage.playLive}>Play live</Button>
    {/if}
  </section>
  <section aria-label="Lock">
    <p>
      {#if isAsked('lock')}
        Then New, Open, recording and throwing away work again.
      {:else if stage.isLocked}
        <b>It is locked.</b> New, Open, recording and throwing away do nothing. Playing works.
      {:else}
        A lock keeps you from losing or replacing something by accident. Playing always works.
      {/if}
    </p>
    {#if isAsked('lock')}
      <Button onclick={stage.stay}>Stay locked</Button>
      <i></i>
      <Button onclick={stage.unlock}>Turn the lock off</Button>
    {:else if stage.isLocked}
      <Button
        isOn
        onclick={() => {
          stage.askToEnd('lock');
        }}>Unlock</Button
      >
    {:else}
      <Button onclick={stage.lock}>Lock</Button>
    {/if}
  </section>
  <footer role="group" aria-label="The next part, and quiet">
    <Button
      isOn={tape.waiting !== null}
      aria-pressed={tape.waiting !== null}
      note="At the next bar. Again takes it back"
      onclick={commands.nextPart}>Next part</Button
    >
    <Button note="All is quiet at once, and the beat goes on" onclick={commands.panic}>Panic</Button
    >
  </footer>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto repeat(2, minmax(0, 1fr)) minmax(0, 1.2fr);
    gap: 0.6rem;
    min-height: 0;
  }
  section {
    display: grid;
    /* As wide as the longest name, also in the wider letters of Linux. */
    grid-template-columns: minmax(0, 1fr) repeat(3, 10.5em);
    align-items: center;
    gap: 0.6rem;
  }
  section > :global(button) {
    height: 100%;
    padding-inline: 0.3em;
  }
  p {
    margin: 0;
    line-height: 1.3;
  }
  footer {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.6rem;
  }
  footer > :global(button) {
    font-size: 1.3rem;
  }
</style>
