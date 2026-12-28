<script lang="ts">
  import { whereText } from '../../arranging';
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
  /** A knob can choose a layer that is further down than the list shows. */
  const showWhen = (isChosen: boolean) => (row: Element) => {
    if (isChosen) row.scrollIntoView({ block: 'nearest' });
  };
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
    <Scroll name="All layers">
      {#each layering.rows as one, at (at)}
        {const { name, muted, volume } = $derived(one)}
        {const about = $derived(aboutRow(one))}
        <div class="row" role="group" aria-label={name} {@attach showWhen(at === layering.at)}>
          <Button
            isLeft
            isOn={at === layering.at}
            aria-pressed={at === layering.at}
            onclick={() => {
              layering.choose(at);
            }}
            ><span class={{ muted }}>{name}</span>
            {#if about}<small>{about}</small>{/if}
            <b>{volumeText(volume)}</b></Button
          >
          <Button
            aria-label="{name} is {muted ? 'off' : 'on'}"
            aria-pressed={!muted}
            onclick={() => layering.toggle(at)}>{muted ? 'Off' : 'On'}</Button
          >
        </div>
      {/each}
    </Scroll>
    <div class="change" role="group" aria-label="Change this layer">
      {#if row}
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
        {#if layering.canBeShorter}
          <Turner
            name="Length"
            text={barsText(row.bars)}
            less="Shorter"
            more="Longer"
            onturn={layering.longerBy}
          />
        {/if}
        <Button onclick={() => session.show('pull')}>Pull into time</Button>
        {#if layering.canSplit}
          <Button onclick={layering.split}>Split by sound</Button>
        {/if}
        {#if row.layer !== null}
          <Button onclick={layering.remove}>Take this layer out</Button>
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
    /* The small screens that are only there to compare have less room. */
    min-height: 0;
    overflow-y: auto;
    /* Room for the line around the button that the arrows are at. */
    padding: 0.3em;
    margin: -0.3em;
  }
</style>
