<script lang="ts">
  import Where from '../../glyphs/Where.svelte';
  import { GROUPS, SPEAKERS } from '../../mixing';
  import type { Session } from '../../session.svelte';
  import Button from '../../sparks/Button.svelte';
  import Scroll from '../../sparks/Scroll.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { mixing } = $derived(session);
  const next = $derived(
    mixing.faded ? `${mixing.faded}. Turn it to Both` : 'Each group has a slider on the deck',
  );

  let isSpeakers = $state(false);
  const rows = $derived(
    mixing.sounding.map((sounding) => {
      const { group, speakers } = sounding.output;
      const choices = isSpeakers
        ? SPEAKERS.map(({ name, value }) => ({
            name,
            isOn: value === speakers,
            choose: () => mixing.send(sounding, { speakers: value }),
          }))
        : GROUPS.map(({ name, value }) => ({
            name,
            isOn: value === group,
            choose: () => mixing.send(sounding, { group: value }),
          }));
      return { name: sounding.name, choices };
    }),
  );
</script>

<div class="page">
  <Where
    news={session.news}
    path={['Mixer', 'Groups', isSpeakers ? 'Speakers' : undefined]}
    next={isSpeakers ? 'Where it comes from' : next}
  >
    {#if session.shows('Speakers')}
      <Button
        size="tight"
        isOn={isSpeakers}
        aria-pressed={isSpeakers}
        onclick={() => {
          isSpeakers = !isSpeakers;
        }}>Speakers</Button
      >
    {/if}
    <Button size="tight" onclick={() => session.show('mixer')}>◀ Mixer</Button>
  </Where>
  <Scroll name="What is in each group">
    {#each rows as { name, choices }, at (at)}
      <div class="row" role="group" aria-label={name}>
        <span>{name}</span>
        {#each choices as { name: choice, isOn, choose } (choice)}
          <Button size="tight" {isOn} aria-pressed={isOn} onclick={choose}>{choice}</Button>
        {/each}
      </div>
    {/each}
  </Scroll>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.4em;
    min-height: 0;
  }
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-auto-flow: column;
    grid-auto-columns: 6em;
    align-items: center;
    gap: 0.4em;
  }
  span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
