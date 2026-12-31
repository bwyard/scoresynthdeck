<script lang="ts">
  import { whereText } from '../../arranging';
  import BarChoice from '../../glyphs/BarChoice.svelte';
  import SoundHead from '../../glyphs/SoundHead.svelte';
  import { tellScrolled } from '../../scrolled';
  import type { Session } from '../../session.svelte';
  import GridRow from '../../sigils/GridRow.svelte';
  import MoreButton from '../../sigils/MoreButton.svelte';
  import Button from '../../sparks/Button.svelte';
  import Scroll from '../../sparks/Scroll.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { arranging, grid, more, tape } = $derived(session);
  const { line } = $derived(grid);
  const hint = $derived.by(() => {
    if (line && grid.hasSound) return 'Touch here for another sound';
    return line && line.closed === undefined ? 'This row has more than one sound' : '';
  });
</script>

<div class="page">
  <SoundHead
    news={session.news}
    name={line?.name ?? 'No sound'}
    {hint}
    before={{
      isOff: grid.at === 0,
      go: () => {
        grid.chooseNext(-1);
      },
    }}
    after={{
      isOff: grid.at >= grid.lines.length - 1,
      go: () => {
        grid.chooseNext(1);
      },
    }}
    onopen={line && grid.hasSound ? grid.openSound : undefined}
  />
  <div class="line" role="group" aria-label="Where you are">
    <Button onclick={session.commands.build}>◀ All parts</Button>
    <h2>Part <b>{arranging.at + 1} {whereText(tape.song)}</b></h2>
    <BarChoice count={grid.bars} bar={grid.bar} onchoose={grid.goToBar} />
    <Button isOn={tape.playing} onclick={grid.togglePlay}>{tape.playing ? 'Stop' : 'Play'}</Button>
    <MoreButton {more} />
    <Button onclick={grid.startAdding}>Add</Button>
  </div>
  {#if grid.lines.length === 0}
    <p>Nothing is in this part yet. Touch Add and pick a sound.</p>
  {:else}
    <div class="rows" {@attach tellScrolled}>
      <Scroll name="Sounds in this part">
        {#each grid.lines as row, at (at)}
          <GridRow {grid} line={row} isChosen={at === grid.at} />
        {/each}
      </Scroll>
    </div>
  {/if}
</div>

<style>
  .page {
    --colour: var(--accent);
    --step: #322e39;
    --strong: #443f4e;
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    gap: var(--gap);
    min-height: 0;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    white-space: nowrap;
  }
  .line > :global(button) {
    flex: none;
  }
  h2 {
    flex: 1;
    min-width: 0;
    margin: 0;
    overflow: hidden;
    font-size: 1rem;
    font-weight: normal;
    text-overflow: ellipsis;
  }
  .rows {
    position: relative;
    display: grid;
    min-height: 0;
  }
  .rows > :global([data-scrolls]) {
    grid-auto-rows: minmax(44px, 4.5em);
    gap: 0.25em;
    max-height: 100%;
    /* On Linux a real bar takes the clicks on the last step. */
    scrollbar-width: none;
  }
  @media (pointer: fine) {
    .rows::after {
      content: '';
      position: absolute;
      top: var(--from);
      right: -0.6rem;
      width: 4px;
      height: var(--seen);
      background: #6a6375;
      border-radius: 2px;
    }
  }
  p {
    align-self: center;
    margin: 0;
    text-align: center;
  }
</style>
