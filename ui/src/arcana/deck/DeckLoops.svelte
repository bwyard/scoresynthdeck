<script lang="ts">
  import { titleOf, whereText } from '../../arranging';
  import Where from '../../glyphs/Where.svelte';
  import { aboutLoop } from '../../keeping.svelte';
  import type { Session } from '../../session.svelte';
  import { barsText, savedAt } from '../../song';
  import Button from '../../sparks/Button.svelte';
  import Scroll from '../../sparks/Scroll.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { keeping, layering, tape } = $derived(session);
</script>

<div class="page">
  <Where
    message={session.message}
    path={['Build', whereText(tape.song), 'Kept loops']}
    next="They are here in every song"
  >
    <Button onclick={() => session.show('layers')}>Layers</Button>
  </Where>
  <section>
    <Scroll>
      {#each keeping.loops as { name, title, bars, tempo }, at (name)}
        <Button
          isLeft
          isOn={at === keeping.at}
          aria-pressed={at === keeping.at}
          note="{barsText(bars)}, speed {Math.round(tempo)}, {savedAt(name)}"
          onclick={() => {
            keeping.choose(at);
          }}>{title}</Button
        >
      {:else}
        <p>
          Nothing is kept yet. Pick a layer or the beat on Layers, and keep it here for other songs.
        </p>
      {/each}
    </Scroll>
    <div class="change">
      <Button disabled={keeping.isBusy} onclick={keeping.keep}
        >Keep {layering.row?.name ?? 'Beat'}</Button
      >
      {#if keeping.chosen}
        <Button disabled={keeping.isBusy} onclick={keeping.put}
          >Put {keeping.chosen.title} in {titleOf(tape.song, tape.song.open)}</Button
        >
        <p>{aboutLoop(keeping.chosen, tape.song)}</p>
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
    gap: 0.6em;
    min-height: 0;
    overflow-y: auto;
    /* Room for the line around the button that the arrows are at. */
    padding: 0.3em;
    margin: -0.3em;
  }
  p {
    margin: 0;
    font-size: 0.85em;
  }
</style>
