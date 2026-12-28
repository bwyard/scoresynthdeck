<script lang="ts">
  import { onDestroy } from 'svelte';
  import SettingsHead from './SettingsHead.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { tapping, tape } = $derived(session);
  /** The finger that pushes, or a key. Another finger can tap meanwhile. */
  let by: number | 'key' | null = null;
  const lean = (how: number, who: number | 'key') => {
    by = who;
    tapping.lean(how);
  };
  const letGo = () => {
    by = null;
    tapping.lean(0);
  };
  const lifted = (who: number | 'key') => {
    if (who === by) letGo();
  };
  const PUSHES = [
    { how: -1, name: 'Hold for slower' },
    { how: 1, name: 'Hold for faster' },
  ] as const;
  onDestroy(letGo);
</script>

<svelte:window
  onpointerup={(event) => {
    lifted(event.pointerId);
  }}
  onpointercancel={(event) => {
    lifted(event.pointerId);
  }}
  onblur={letGo}
  onkeyup={() => {
    lifted('key');
  }}
/>

<div class="page">
  <SettingsHead {session} page="tapping" next="To play with a record or another player" />
  <!-- A finger counts when it comes down. The arrows and Enter have no finger. -->
  <Button
    note="On the beat, four times or more"
    onpointerdown={(event) => {
      tapping.tap(event.timeStamp);
    }}
    onclick={(event) => {
      if (event.detail === 0) tapping.tap(event.timeStamp);
    }}>Tap the speed</Button
  >
  <p>Speed <b>{Math.round(tape.song.tempo * 10) / 10}</b></p>
  <footer role="group" aria-label="Push the speed">
    {#each PUSHES as { how, name } (how)}
      <Button
        isOn={tapping.pushing === how}
        aria-pressed={tapping.pushing === how}
        note="Let go and the speed goes back"
        onpointerdown={(event) => {
          lean(how, event.pointerId);
        }}
        onkeydown={(event) => {
          if (event.key === 'Enter' && !event.repeat) lean(how, 'key');
        }}>{name}</Button
      >
    {/each}
  </footer>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1.4fr) auto minmax(0, 1fr);
    gap: 0.6rem;
    min-height: 0;
  }
  .page > :global(button),
  footer > :global(button) {
    font-size: 1.3rem;
    touch-action: none;
  }
  .page :global(small) {
    font-size: 1rem;
  }
  p {
    margin: 0;
    font-size: 1.3rem;
    text-align: center;
  }
  footer {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.6rem;
  }
</style>
