<script lang="ts">
  import Slope from '../../glyphs/Slope.svelte';
  import Turner from '../../glyphs/Turner.svelte';
  import Where from '../../glyphs/Where.svelte';
  import type { Session } from '../../session.svelte';
  import Button from '../../sparks/Button.svelte';
  import ChoiceBox from '../../sparks/ChoiceBox.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { layering, sweeping } = $derived(session);
  const knob = $derived(sweeping.lists[0]);
  const numbers = $derived(sweeping.lists.slice(1));
</script>

<div class="page">
  <Where
    news={session.news}
    path={['Layers', layering.row?.name, 'Slow move']}
    next="The song turns this knob for you"
  >
    <Button onclick={() => session.show('layers')}>All layers</Button>
  </Where>
  <section aria-label="Slow move">
    <div class="choices">
      {#if knob}
        <div class="knob">
          <span>{knob.name}</span>
          <ChoiceBox
            label={knob.name}
            choices={knob.choices.map((name) => ({ name }))}
            at={knob.at}
            onchange={knob.choose}
          />
        </div>
      {/if}
      {#each numbers as list (list.name)}
        <Turner
          name={list.name}
          text={list.choices[list.at]}
          less="{list.name}: less"
          more="{list.name}: more"
          onturn={(by) => sweeping.step(list, by)}
        />
      {/each}
    </div>
    <div class="result">
      <Slope {...sweeping.slope} />
      <p>{sweeping.about}</p>
      <Button onclick={sweeping.make}>Make it</Button>
      <small>For a longer one, let this part play more often on Build.</small>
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
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 0.8em;
    min-height: 0;
  }
  section > div {
    display: grid;
    align-content: start;
    gap: 0.4em;
  }
  .knob {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: 0.6em;
  }
  p {
    margin: 0;
    line-height: 1.2;
  }
</style>
