<script lang="ts">
  import KnobCard from '../../glyphs/KnobCard.svelte';
  import { NAME_IT } from '../../glyphs/NameBox.svelte';
  import TitleButton from '../../glyphs/TitleButton.svelte';
  import Where from '../../glyphs/Where.svelte';
  import { partName } from '../../parts';
  import { capital } from '../../paths';
  import type { Session } from '../../session.svelte';
  import KeepSound from '../../sigils/KeepSound.svelte';
  import Button from '../../sparks/Button.svelte';

  type Props = { session: Session };
  /** Every setting of the chosen sound, like the front of a synth. */
  const { session }: Props = $props();
  const { adjusting, mine } = $derived(session);
  const openSounds = () => session.show('sounds');
</script>

<div class="page">
  <Where
    news={session.news}
    path={[capital(partName(session.selected)), session.isChanged ? 'changed' : undefined]}
    next={mine.naming ? NAME_IT : 'Knobs 1 to 4 turn the framed card'}
  >
    {#snippet before()}
      <TitleButton
        name={session.nameFor(session.selected) ?? '...'}
        opens="Another sound"
        hasList
        onclick={openSounds}
      />
    {/snippet}
    {#if !mine.naming}
      <Button size="tight" isOn aria-pressed="true" onclick={openSounds}>All settings</Button>
      <Button size="tight" onclick={() => session.showEffects(null)}>Its effects</Button>
      <Button size="tight" onclick={mine.beginKeeping}>Keep this sound</Button>
    {/if}
  </Where>
  {#if mine.naming}
    <KeepSound {session} />
  {:else}
    <div class="cards" role="group" aria-label="Settings of this sound">
      {#each adjusting.cards as { id, name, settings } (id)}
        <KnobCard
          {name}
          knobsName="Knobs of this sound"
          sliders={settings.map(({ slider }) => slider)}
          isChosen={id === adjusting.chosen?.id}
          onchoose={() => {
            adjusting.choose(id);
          }}
          onturn={(knob, value) => {
            adjusting.slide(id, knob, value);
          }}
        />
      {/each}
    </div>
  {/if}
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    gap: 0.4em;
    min-height: 0;
  }
  .cards {
    --knobs: repeat(4, minmax(0, 1fr));
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-auto-rows: minmax(max-content, 11em);
    gap: 0.6em;
    min-height: 0;
    /* Room for the line around what the arrows are at. */
    margin: -4px;
    padding: 4px;
    overflow-y: auto;
    scrollbar-width: none;
  }
</style>
