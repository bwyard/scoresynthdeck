<script lang="ts">
  import { partText } from '../../arranging';
  import { colourOf, partName } from '../../parts';
  import { noteName } from '../../notes';
  import Button from '../../sparks/Button.svelte';
  import { capital } from '../../paths';
  import type { Session } from '../../session.svelte';
  import SongSettings from '../../sigils/SongSettings.svelte';
  import Steps from '../../sigils/Steps.svelte';
  import Swing from '../../sigils/Swing.svelte';
  import Where from '../../glyphs/Where.svelte';

  type Props = {
    session: Session;
    /** Shows all sounds at once, where there is room for them. */
    onall?: () => void;
  };
  const { session, onall }: Props = $props();

  const others = $derived(
    session.beatParts.filter(
      (part) =>
        part !== session.selected && session.tape.song.steps[part]?.some((note) => note !== null),
    ),
  );
</script>

<div>
  <Where
    news={session.news}
    path={['Beat', capital(partName(session.selected)), partText(session.tape.song)]}
    next="Hit a pad to go to its beat"
  />
  <header role="group" aria-label="Which sound">
    <Button size="tight" aria-label="Sound before" onclick={session.commands.previousSound}
      >◀</Button
    >
    <strong
      style:color={colourOf(session.selected)}
      class={{ playing: session.lights.isPlaying(session.selected) }}
      >{session.padName(session.selected)}</strong
    >
    <Button size="tight" aria-label="Sound after" onclick={session.commands.nextSound}>▶</Button>
    <p>
      {session.stepNote === undefined
        ? 'Touch a step to add it'
        : `Touch a step to add ${noteName(session.stepNote)}`}
    </p>
    {#if onall}<Button size="tight" onclick={onall}>Show all sounds</Button>{/if}
  </header>
  <Steps {session} />
  <p class="others">
    {#if others.length}
      Also playing:
      {#each others as part (part)}
        <span style:--colour={colourOf(part)} class={{ playing: session.lights.isPlaying(part) }}
          >{session.padName(part)}</span
        >
      {/each}
    {:else}
      No other sound has a beat yet
    {/if}
  </p>
  <footer role="group" aria-label="Bottom bar">
    <SongSettings tape={session.tape} />
    <Swing tape={session.tape} />
  </footer>
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr) auto auto;
    grid-template-columns: minmax(0, 1fr);
    gap: 0.3rem;
  }
  header {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    white-space: nowrap;
  }
  /* Wide enough for a finger. */
  header > :global(button) {
    min-width: 44px;
  }
  strong {
    padding: 0 0.4rem;
    border-radius: 6px;
    font-size: 1.5rem;
    line-height: 1.2;
  }
  p {
    margin: 0;
    font-size: 1rem;
    line-height: 1.25;
  }
  header p {
    flex: 1;
  }
  .others {
    padding: 2px 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  span {
    padding: 0 0.3rem;
    border-radius: 5px;
    color: var(--colour);
  }
  .playing {
    outline: 2px solid currentColor;
    outline-offset: -2px;
  }
  footer {
    display: flex;
    gap: 1.5rem;
  }
</style>
