<script lang="ts">
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import SettingsHead from './SettingsHead.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { clicks } = $derived(session);
</script>

<div class="page">
  <SettingsHead {session} page="clicks" next="Click notes are only for test sessions" />
  <section aria-label="Click notes">
    <Button isOn={clicks.isOn} aria-pressed={clicks.isOn} onclick={clicks.toggle}
      >Write click notes: {clicks.isOn ? 'on' : 'off'}</Button
    >
    <p>
      While this is on, the deck writes down which buttons you use and when. That shows us what is
      hard to find. It never writes sounds, songs, names, files or what you type.
    </p>
    <p>
      The notes are in one file on this computer, and are never sent anywhere. They stop when you
      close the app.
    </p>
    {#if clicks.problem}<p role="alert">{clicks.problem}</p>{/if}
    {#if clicks.path}<p class="path">{clicks.path}</p>{/if}
  </section>
  <footer role="group" aria-label="Bottom bar">
    {#if clicks.isAsking}
      <p role="alert">Throw all click notes away for good?</p>
      <Button onclick={clicks.ask}>No</Button>
      <Button onclick={clicks.throwAway}>Yes, throw away</Button>
    {:else}
      <Button aria-expanded={clicks.path !== undefined} onclick={clicks.showPath}
        >Show where the file is</Button
      >
      <Button disabled={clicks.isEmpty} onclick={clicks.ask}>Throw the notes away</Button>
    {/if}
  </footer>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    gap: 0.4rem;
    min-height: 0;
  }
  section {
    display: grid;
    align-content: start;
    justify-items: start;
    gap: 0.5rem;
    min-height: 0;
    overflow-y: auto;
  }
  section > :global(button) {
    padding-inline: 1.2rem;
  }
  p {
    margin: 0;
    line-height: 1.3;
  }
  .path {
    color: var(--accent);
    overflow-wrap: anywhere;
    user-select: text;
  }
  footer {
    display: flex;
    align-items: center;
    justify-content: end;
    gap: 0.6rem;
  }
</style>
