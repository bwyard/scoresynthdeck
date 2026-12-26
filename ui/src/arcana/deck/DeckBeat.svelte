<script lang="ts">
  import { colourOf, partName } from '../../parts';
  import { capital } from '../../paths';
  import type { Session } from '../../session.svelte';
  import SongSettings from '../../sigils/SongSettings.svelte';
  import Steps from '../../sigils/Steps.svelte';
  import Where from '../../glyphs/Where.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const others = $derived(
    session.beatParts.filter(
      (part) =>
        part !== session.selected && session.tape.song.steps[part]?.some((note) => note !== null),
    ),
  );
</script>

<div>
  <Where
    message={session.message}
    path={['Beat', capital(partName(session.selected))]}
    next="Hit a pad to pick its sound"
  />
  <strong
    style:color={colourOf(session.selected)}
    class={{ playing: session.lights.isPlaying(session.selected) }}
    >{session.padName(session.selected)}</strong
  >
  <p>Touch the steps where it plays</p>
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
  <footer><SongSettings tape={session.tape} /></footer>
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr) auto auto;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: baseline;
    gap: 0.3rem 1rem;
  }
  div > :global(section),
  .others,
  footer {
    grid-column: 1 / -1;
  }
  div > :global(section) {
    align-self: stretch;
  }
  strong {
    padding: 0 0.4rem;
    margin-left: -0.4rem;
    border-radius: 6px;
    font-size: 1.5rem;
    line-height: 1.2;
  }
  p {
    margin: 0;
    font-size: 1rem;
    line-height: 1.25;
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
    gap: 2rem;
  }
</style>
