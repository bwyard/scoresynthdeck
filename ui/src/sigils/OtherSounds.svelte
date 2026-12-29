<script lang="ts">
  import { beatOf } from '../hits';
  import { colourOf } from '../parts';
  import type { Session } from '../session.svelte';

  type Props = { session: Session };
  /** What else has a beat. A name lights up when its sound plays. */
  const { session }: Props = $props();
  const others = $derived(
    session.beatParts.filter(
      (part) => part !== session.selected && beatOf(session.tape.song, part).length > 0,
    ),
  );
</script>

<p>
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

<style>
  p {
    margin: 0;
    padding: 2px 0;
    line-height: 1.25;
  }
  span {
    padding: 0 0.3rem;
    border-radius: 5px;
    color: var(--colour);
    white-space: nowrap;
  }
  .playing {
    outline: 2px solid currentColor;
    outline-offset: -2px;
  }
</style>
