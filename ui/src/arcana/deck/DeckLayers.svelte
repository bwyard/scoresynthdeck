<script lang="ts">
  import { whereText } from '../../arranging';
  import Slope from '../../glyphs/Slope.svelte';
  import Turner from '../../glyphs/Turner.svelte';
  import Where from '../../glyphs/Where.svelte';
  import { aboutRow, volumeText } from '../../layering.svelte';
  import type { Session } from '../../session.svelte';
  import { barsText } from '../../song';
  import Button from '../../sparks/Button.svelte';
  import Scroll from '../../sparks/Scroll.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { layering, tape } = $derived(session);
  const row = $derived(layering.row);
  const sweep = $derived(tape.song.layers[row?.layer ?? -1]?.sweep);
  /** Where a move like this one is made. */
  const remade = $derived(sweep?.sound ? `pick ${sweep.sound}` : 'pick any layer');
  const isArranged = $derived(tape.song.order.length > 0);
</script>

<div class="page">
  <Where
    news={session.news}
    path={['Build', whereText(tape.song), 'Layers']}
    next="100 is as loud as it was made"
  >
    <Button onclick={() => session.show('loops')}>Kept loops</Button>
    <Button onclick={() => session.show('steps')}>Notes</Button>
    <Button onclick={session.commands.build}>All parts</Button>
  </Where>
  <section>
    <Scroll>
      {#each layering.rows as one, at (at)}
        {const { name, muted, volume, isMove } = $derived(one)}
        {const about = $derived(aboutRow(one))}
        <div class="row" role="group" aria-label={name}>
          <Button
            isLeft
            isOn={at === layering.at}
            aria-pressed={at === layering.at}
            onclick={() => {
              layering.choose(at);
            }}
            ><span class={{ muted }}>{name}</span>
            {#if about}<small>{about}</small>{/if}
            {#if !isMove}<b>{volumeText(volume)}</b>{/if}</Button
          >
          <Button
            aria-label="{name} is {muted ? 'off' : 'on'}"
            aria-pressed={!muted}
            onclick={() => layering.toggle(at)}>{muted ? 'Off' : 'On'}</Button
          >
        </div>
      {/each}
    </Scroll>
    <div class="change">
      {#if row}
        {#if sweep}
          <Slope {...sweep} />
          <small>To change it, make it again: {remade}, then Slow move.</small>
        {:else}
          <Turner
            name="How loud"
            text={volumeText(row.volume)}
            less="Softer"
            more="Louder"
            onturn={layering.louder}
          />
          {#if isArranged}
            <Button onclick={layering.everywhere}>As loud in all parts</Button>
          {/if}
        {/if}
        {#if layering.canBeShorter}
          <Turner
            name={row.isMove ? '' : 'Length'}
            label="Length"
            text={barsText(row.bars)}
            less="Shorter"
            more="Longer"
            onturn={layering.longerBy}
          />
        {/if}
        <div class="pair">
          {#if !row.isMove}
            <Button onclick={() => session.show('sweep')}>Slow move</Button>
          {/if}
          {#if row.layer !== null}
            <Button onclick={layering.remove}>Take this layer out</Button>
          {/if}
        </div>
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
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 3.6em;
    gap: 0.3em;
  }
  .row > :global(button:first-child) {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.6em;
  }
  .muted {
    text-decoration: line-through;
  }
  .change {
    display: grid;
    align-content: start;
    gap: 0.4em;
  }
  .pair {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: auto;
    gap: 0.4em;
  }
</style>
