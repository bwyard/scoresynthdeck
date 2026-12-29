<script lang="ts">
  import { titleOf, whereText } from '../../arranging';
  import Where from '../../glyphs/Where.svelte';
  import { aboutLoop, loopNote, loopTitle } from '../../keeping.svelte';
  import type { Session } from '../../session.svelte';
  import Button from '../../sparks/Button.svelte';
  import Scroll from '../../sparks/Scroll.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { keeping, layering, tape } = $derived(session);
</script>

<div class="page">
  <Where
    news={session.news}
    path={['Build', whereText(tape.song), 'Kept loops']}
    next="They are here in every song"
  >
    <Button onclick={() => session.show('layers')}>Layers</Button>
  </Where>
  <section>
    <Scroll name="All kept loops">
      {#each keeping.loops as loop, at (loop.name)}
        <Button
          isLeft
          isOn={at === keeping.at}
          aria-pressed={at === keeping.at}
          note={loopNote(loop)}
          onclick={() => {
            keeping.choose(at);
          }}>{loopTitle(loop)}</Button
        >
      {:else}
        <p>
          Nothing is kept yet. Pick a layer or the beat on Layers, and keep it here for other songs.
        </p>
      {/each}
    </Scroll>
    <div class="change" role="group" aria-label="Keep, put and hear">
      {#if layering.row?.isMove}
        <p>A slow move stays in its song. Pick another layer to keep.</p>
      {:else if !keeping.isAsking}
        <Button disabled={keeping.isBusy} onclick={keeping.keep}
          >Keep {layering.row?.name ?? 'Beat'}</Button
        >
      {/if}
      {#if keeping.chosen}
        {const title = $derived(loopTitle(keeping.chosen))}
        {const isWhole = $derived(keeping.chosen.problem === null)}
        {#if isWhole && !keeping.isAsking}
          <Button disabled={keeping.isBusy} onclick={keeping.put}
            >Put {title} in {titleOf(tape.song, tape.song.open)}</Button
          >
        {/if}
        <div class="pair">
          {#if isWhole}
            <Button
              isOn={keeping.isHearing}
              aria-pressed={keeping.isHearing}
              disabled={keeping.isBusy}
              onclick={keeping.toggleHear}>Hear it</Button
            >
          {/if}
          <Button aria-expanded={keeping.isAsking} disabled={keeping.isBusy} onclick={keeping.ask}
            >Throw away</Button
          >
        </div>
        {#if keeping.isAsking}
          <p role="alert">Throw {title} away for good? Songs that have it keep it.</p>
          <div class="pair">
            <Button onclick={keeping.ask}>No</Button>
            <Button disabled={keeping.isBusy} onclick={keeping.throwAway}>Yes, throw away</Button>
          </div>
        {:else}
          <p>{aboutLoop(keeping.chosen, tape.song)}</p>
        {/if}
      {/if}
    </div>
  </section>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    gap: 0.4em;
    min-height: 0;
  }
  section {
    display: grid;
    grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr);
    gap: 0.8em;
    min-height: 0;
  }
  .change {
    display: grid;
    align-content: start;
    /* A long name takes two lines, and its button is as high as that. */
    grid-auto-rows: max-content;
    gap: 0.6em;
    min-height: 0;
    overflow-y: auto;
    /* Room for the line around the button that the arrows are at. */
    padding: 0.3em;
    margin: -0.3em;
  }
  .pair {
    display: grid;
    grid-auto-flow: column;
    gap: 0.3em;
  }
  .pair > :global(button) {
    padding-inline: 0.2em;
  }
  p {
    margin: 0;
    font-size: 0.85em;
  }
</style>
