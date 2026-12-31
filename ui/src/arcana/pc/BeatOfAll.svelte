<script lang="ts">
  import { partText } from '../../arranging';
  import Where from '../../glyphs/Where.svelte';
  import { noteName } from '../../notes';
  import { PIANO } from '../../parts';
  import type { Session } from '../../session.svelte';
  import { PAGE_NAMES } from '../../click-names';
  import BackToGrid from '../../sigils/BackToGrid.svelte';
  import BeatRow from '../../sigils/pc/BeatRow.svelte';
  import StepLength from '../../sigils/StepLength.svelte';
  import StepPages from '../../sigils/StepPages.svelte';
  import Button from '../../sparks/Button.svelte';
  import Scroll from '../../sparks/Scroll.svelte';
  import DeckBeat from '../deck/DeckBeat.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { beating } = $derived(session);
  const numbers = $derived(beating.stepsOf(PIANO));
  const missed = $derived(beating.missedBy(session.beatParts));
  const tip = $derived(
    session.stepNote === undefined
      ? 'Click a step to add the sound'
      : `Click a step to add ${noteName(session.stepNote)}`,
  );
</script>

{#if session.isOneSound}
  <DeckBeat
    {session}
    onall={() => {
      session.showOneSound(false);
    }}
  />
{:else}
  <div style:--steps={numbers.length}>
    <Where
      news={session.news}
      path={[PAGE_NAMES.beat, session.padName(session.selected), partText(session.tape.song)]}
      next={missed ?? tip}
    >
      {#snippet before()}<BackToGrid {session} />{/snippet}
      <StepPages {beating} />
      <StepLength {beating} />
    </Where>
    <p>
      <Button
        size="small"
        onclick={() => {
          session.showOneSound(true);
        }}>Show one sound</Button
      >
      {#each numbers as { step, isStrong, isNow } (step)}
        <b aria-hidden="true" class={{ strong: isStrong, now: isNow }}>{step + 1}</b>
      {/each}
    </p>
    <Scroll>
      {#each session.beatParts as part (part)}
        <BeatRow {session} {part} />
      {/each}
    </Scroll>
  </div>
{/if}

<style>
  div {
    --places: 11rem repeat(var(--steps), minmax(0, 1fr));
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    gap: 0.25rem;
  }
  p {
    display: grid;
    grid-template-columns: var(--places);
    gap: 3px;
    margin: 0;
    font-size: 0.75rem;
    line-height: 1.1;
    text-align: center;
  }
  /* A mouse needs less room than a finger, and the screen makes every button larger. */
  p > :global(button[type]) {
    min-height: 27px;
  }
  b {
    align-self: center;
    padding-block: 2px;
    font-weight: normal;
    opacity: 0.6;
  }
  .strong {
    font-weight: bold;
    opacity: 1;
  }
  .now {
    color: #1d1b22;
    background: #fff;
    border-radius: 4px;
    opacity: 1;
  }
</style>
