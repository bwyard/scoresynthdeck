<script lang="ts">
  import { MOST_TIMES, NAME_CHOICES, orderOf, placeWords, whereText } from '../../arranging';
  import LoopButton from '../../sigils/LoopButton.svelte';
  import OnlyHere from '../../sigils/OnlyHere.svelte';
  import Where from '../../glyphs/Where.svelte';
  import type { Session } from '../../session.svelte';
  import Button from '../../sparks/Button.svelte';
  import ChoiceBox from '../../sparks/ChoiceBox.svelte';
  import Scroll from '../../sparks/Scroll.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { tape, arranging } = $derived(session);
  const order = $derived(orderOf(tape.song));
  const isArranged = $derived(tape.song.order.length > 0);
  const places = $derived(
    order.map((place, at) => ({
      ...placeWords(tape.song, place, at),
      isChosen: at === arranging.at,
      isNext: at === tape.waiting,
    })),
  );
  const plays = [
    { name: 'This part', what: 'part' },
    { name: 'The change', what: 'change' },
    { name: 'Whole song', what: 'whole' },
  ] as const;
</script>

<div>
  <Where
    news={session.news}
    path={['Build', whereText(tape.song)]}
    next={isArranged ? 'Beat and Main are for this part' : ''}
  >
    {#snippet before()}<LoopButton looping={session.looping} />{/snippet}
    {#if isArranged}
      <section>
        <span>Play</span>
        {#each plays as { name, what } (what)}
          {const isOn = $derived(tape.plays === what)}
          <Button {isOn} aria-pressed={isOn} onclick={() => tape.play(what)}>{name}</Button>
        {/each}
      </section>
    {/if}
  </Where>
  <Scroll columns={4} name="All parts">
    {#each places as { title, note, name, isChosen, isNext }, at (at)}
      <Button
        isOn={isChosen}
        hasMark={isNext || at === tape.place}
        aria-pressed={isChosen}
        aria-label={name}
        note={isNext ? 'at the next bar' : note}
        onclick={() => arranging.pick(at)}>{at + 1} {title}</Button
      >
    {/each}
  </Scroll>
  {#if arranging.hasOthers}<OnlyHere {session} />{/if}
  {#if isArranged}
    <section aria-label="This part">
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
  <section aria-label="Copy, layers and notes">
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
  /* This many buttons in a row leave no room for the wide letters of some computers. */
  section > :global(button) {
    padding-inline: 0.2em;
  }
  span {
    align-self: center;
    opacity: 0.7;
  }
  p {
    margin: 0;
  }
</style>
