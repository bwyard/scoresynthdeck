<script lang="ts">
  import { partText } from '../../arranging';
  import { beatOf } from '../../hits';
  import { colourOf, partName } from '../../parts';
  import { noteName } from '../../notes';
  import Button from '../../sparks/Button.svelte';
  import { capital } from '../../paths';
  import type { Session } from '../../session.svelte';
  import LoopButton from '../../sigils/LoopButton.svelte';
  import SongSettings from '../../sigils/SongSettings.svelte';
  import StepLength from '../../sigils/StepLength.svelte';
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
      (part) => part !== session.selected && beatOf(session.tape.song, part).length > 0,
    ),
  );
  const missed = $derived(session.beating.missedBy([session.selected]));
  const tip = $derived(
    session.stepNote === undefined
      ? 'Touch a step to add it'
      : `Touch a step to add ${noteName(session.stepNote)}`,
  );
</script>

<div class="page">
  <span class="loop"><LoopButton looping={session.looping} /></span>
  <Where
    news={session.news}
    path={['Beat', capital(partName(session.selected)), partText(session.tape.song)]}
    next={tip}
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
    {#if onall}<Button size="tight" onclick={onall}>Show all sounds</Button>{/if}
  </header>
  <Steps {session} />
  <div class="under">
    <!-- Above Speed: from the steps, the arrows come to both of them on the way down. -->
    <StepLength beating={session.beating} />
    <p class="others">
      {#if missed}<b>{missed}</b>{/if}
      {#if others.length}
        Also playing:
        {#each others as part (part)}
          <span style:--colour={colourOf(part)} class={{ playing: session.lights.isPlaying(part) }}
            >{session.padName(part)}</span
          >
        {/each}
      {:else if !missed}
        No other sound has a beat yet
      {/if}
    </p>
  </div>
  <footer role="group" aria-label="Bottom bar">
    <SongSettings tape={session.tape} />
    <Swing tape={session.tape} />
  </footer>
</div>

<style>
  .page {
    position: relative;
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr) auto auto;
    grid-template-columns: minmax(0, 1fr);
    gap: 0.3rem;
  }
  /* Beside both lines above the steps. */
  .loop {
    position: absolute;
    padding: 0;
  }
  .page > :global(header) {
    padding-left: 9em;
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
  header > :global(button:nth-of-type(3)) {
    margin-left: auto;
  }
  /* A long name makes room for the buttons. */
  strong {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    padding: 0 0.4rem;
    border-radius: 6px;
    font-size: 1.5rem;
    line-height: 1.35;
  }
  p {
    margin: 0;
    font-size: 1rem;
    line-height: 1.25;
  }
  .under {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }
  b {
    margin-right: 0.6em;
    color: var(--accent);
  }
  /* Two lines are as high as the buttons beside it. */
  .others {
    flex: 1;
    min-width: 0;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    padding: 2px 0;
    overflow: hidden;
  }
  .others span {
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
