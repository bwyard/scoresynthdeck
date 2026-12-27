<script lang="ts">
  import {
    MOST_TIMES,
    NAME_CHOICES,
    orderOf,
    timesText,
    titleOf,
    whereText,
  } from '../../arranging';
  import OnlyHere from '../../sigils/OnlyHere.svelte';
  import Where from '../../glyphs/Where.svelte';
  import type { Session } from '../../session.svelte';
  import { barsText } from '../../song';
  import Button from '../../sparks/Button.svelte';
  import ChoiceBox from '../../sparks/ChoiceBox.svelte';
  import Scroll from '../../sparks/Scroll.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { tape, arranging } = $derived(session);
  const order = $derived(orderOf(tape.song));
  const isArranged = $derived(tape.song.order.length > 0);
  const places = $derived(
    order.map(({ section, times }, at) => {
      const title = titleOf(tape.song, section);
      const bars = barsText(tape.song.sections[section]?.bars ?? 0);
      return {
        title,
        note: `${bars}, ${timesText(times)}`,
        name: `${title}, place ${String(at + 1)}, ${timesText(times)}`,
        isChosen: at === arranging.at,
      };
    }),
  );
  const plays = $derived([
    { name: 'This part', whole: false, isOn: !tape.isWhole },
    { name: 'Whole song', whole: true, isOn: tape.isWhole },
  ]);
</script>

<div>
  <Where
    message={session.message}
    path={['Build', whereText(tape.song)]}
    next={isArranged ? 'Beat and Main are for this part' : ''}
  >
    {#if isArranged}
      <span>Play</span>
      {#each plays as { name, whole, isOn } (name)}
        <Button {isOn} aria-pressed={isOn} onclick={() => tape.playWhole(whole)}>{name}</Button>
      {/each}
    {/if}
  </Where>
  <Scroll columns={4}>
    {#each places as { title, note, name, isChosen }, at (at)}
      <Button
        isOn={isChosen}
        hasMark={at === tape.place}
        aria-pressed={isChosen}
        aria-label={name}
        {note}
        onclick={() => arranging.pick(at)}>{at + 1} {title}</Button
      >
    {/each}
  </Scroll>
  {#if arranging.hasOthers}<OnlyHere {session} />{/if}
  {#if isArranged}
    <section>
      <ChoiceBox
        label="Name of this part"
        choices={NAME_CHOICES}
        at={arranging.name}
        onchange={arranging.setName}
      />
      <Button disabled={arranging.at === 0} onclick={() => arranging.moveBy(-1)}>◀ Earlier</Button>
      <Button disabled={arranging.at === order.length - 1} onclick={() => arranging.moveBy(1)}
        >Later ▶</Button
      >
      <Button disabled={arranging.times === 1} onclick={() => arranging.timesBy(-1)}
        >Less often</Button
      >
      <Button disabled={arranging.times === MOST_TIMES} onclick={() => arranging.timesBy(1)}
        >More often</Button
      >
    </section>
  {:else}
    <p>
      This loop is your first part. Copy it, change the copy, and you have a verse and a chorus.
    </p>
  {/if}
  <section>
    <Button disabled={!arranging.canCopy} onclick={arranging.copy}>Copy this part and go on</Button>
    {#if isArranged}
      <Button disabled={!arranging.canRepeat} onclick={arranging.again}>Play it again later</Button>
      <Button disabled={order.length === 1} onclick={arranging.remove}>Take it out</Button>
    {/if}
    <Button onclick={() => session.show('layers')}>Layers</Button>
    <Button onclick={() => session.show('steps')}>Notes</Button>
  </section>
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto auto;
    grid-template-columns: minmax(0, 1fr);
    gap: 0.4em;
    min-height: 0;
  }
  section {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: auto;
    gap: 0.3em;
  }
  /* Five buttons in a row leave no room for the wide letters of some computers. */
  section > :global(button) {
    padding-inline: 0.2em;
  }
  span {
    opacity: 0.7;
  }
  p {
    margin: 0;
  }
</style>
