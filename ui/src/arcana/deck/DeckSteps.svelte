<script lang="ts">
  import { tick } from 'svelte';
  import { titleOf } from '../../arranging';
  import StepRow from '../../glyphs/StepRow.svelte';
  import Turner from '../../glyphs/Turner.svelte';
  import Where from '../../glyphs/Where.svelte';
  import { lengthText, loudnessText } from '../../listing';
  import { noteName } from '../../notes';
  import { STEPS } from '../../song';
  import type { Session } from '../../session.svelte';
  import Button from '../../sparks/Button.svelte';
  import ChoiceBox from '../../sparks/ChoiceBox.svelte';
  import Scroll from '../../sparks/Scroll.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { listing, tape } = $derived(session);
  const { played } = $derived(listing.row);
  const text = <Value,>(value: Value | undefined, inWords: (value: Value) => string) =>
    value === undefined ? undefined : inWords(value);
  const turners = $derived([
    {
      what: 'note',
      name: 'Note',
      text: text(played?.note, noteName),
      less: 'Lower note',
      more: 'Higher note',
    },
    {
      what: 'loudness',
      name: 'Loudness',
      text: text(played?.loudness, loudnessText),
      less: 'Softer',
      more: 'Louder',
    },
    {
      what: 'length',
      name: 'Length',
      text: text(played?.length, lengthText),
      less: 'Shorter',
      more: 'Longer',
    },
  ] as const);

  const { step } = $derived(listing.row);
  const { rightStep } = $derived(listing);

  let list = $state<HTMLElement>();
  /** A line can be gone after OK. The arrows then go on from the one that is chosen. */
  const pressLine = async () => {
    await listing.toggle();
    await tick();
    list?.querySelector<HTMLElement>('[data-chosen]')?.focus();
  };
</script>

<div class="page">
  <Where
    message={session.message}
    path={['Build', titleOf(tape.song, tape.song.open), 'Notes']}
    next={listing.closed ? '' : listing.about}
  >
    <div class="layer">
      <ChoiceBox
        label="What to show"
        choices={listing.choices}
        at={listing.chosen}
        onchange={(at) => {
          const choice = listing.choices[at];
          if (choice) listing.show(choice.shown);
        }}
      />
    </div>
    <Button onclick={listing.newLayer}>New layer</Button>
    <Button onclick={session.commands.build}>All parts</Button>
  </Where>
  {#if listing.closed}
    <p>{listing.closed}</p>
  {:else}
    <section>
      <div
        class="list"
        role="group"
        aria-label="Steps"
        bind:this={list}
        onpointerdown={listing.hold}
        onwheel={listing.hold}
      >
        <!-- Every line says these words itself to who can't see them. -->
        <div class="headings" aria-hidden="true">
          <small class="note">Note</small>
          {#if listing.hasLoudness}
            <small>Loud</small>
            <small>Long</small>
          {/if}
        </div>
        <Scroll>
          {#each listing.rows as row, at (`${String(row.step)}.${String(row.nth)}`)}
            {const isNow = $derived(row.step === listing.now)}
            <StepRow
              {row}
              {isNow}
              isChosen={at === listing.at}
              isFollowed={isNow && listing.isFollowing}
              onchoose={() => {
                listing.goTo(at);
              }}
              onok={pressLine}
            />
          {/each}
        </Scroll>
      </div>
      <div class="ways">
        <Button
          aria-label="Bar before"
          note="bar"
          disabled={!listing.hasBars}
          onclick={() => {
            listing.goToBar(-1);
          }}>▲</Button
        >
        <Button
          aria-label="Line before"
          note="line"
          onclick={() => {
            listing.goTo(listing.at - 1);
          }}>▲</Button
        >
        <Button
          aria-label="Next line"
          note="line"
          onclick={() => {
            listing.goTo(listing.at + 1);
          }}>▼</Button
        >
        <Button
          aria-label="Next bar"
          note="bar"
          disabled={!listing.hasBars}
          onclick={() => {
            listing.goToBar(1);
          }}>▼</Button
        >
      </div>
      <div class="change">
        <Turner
          name="Step"
          text={played && String((step % STEPS) + 1)}
          less="Earlier"
          more="Later"
          onturn={listing.move}
          fix={rightStep === undefined
            ? undefined
            : { name: `Put on step ${String(rightStep + 1)}`, onclick: listing.straighten }}
        />
        {#each turners as { what, ...turner } (what)}
          <Turner {...turner} onturn={(by) => listing.nudge(what, by)} />
        {/each}
        <div class="line">
          {#if !played || listing.hasChords}
            <Button onclick={listing.add}>Add {listing.adds}</Button>
          {/if}
          {#if played}
            <Button onclick={listing.toggle}>Take away</Button>
          {/if}
        </div>
      </div>
    </section>
  {/if}
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    gap: 0.35em;
    min-height: 0;
  }
  .layer {
    max-width: 11.5em;
  }
  section {
    display: grid;
    grid-template-columns: minmax(0, 1.25fr) 2.9em minmax(0, 1fr);
    gap: 0.6em;
    min-height: 0;
  }
  .list {
    /* Not in rem: on the deck the browser of Linux does not make those larger with the rest. */
    --places: 2.9em 1.4em 2.6em 2em 2.4em minmax(0, 1fr);
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    min-height: 0;
  }
  .headings {
    display: grid;
    grid-template-columns: var(--places);
    gap: 0.5em;
    height: 1.3em;
    padding: 0 0.4em;
    font-size: 1rem;
    line-height: 1.2;
    text-align: right;
    white-space: nowrap;
  }
  small {
    font-size: 0.75rem;
    opacity: 0.8;
  }
  .note {
    grid-column: 3;
    text-align: left;
  }
  .list > :global([data-scrolls]) {
    gap: 1px;
  }
  .ways {
    display: grid;
    align-content: center;
    gap: 0.3em;
  }
  .change {
    display: grid;
    align-content: space-between;
  }
  .line {
    display: grid;
    grid-auto-columns: auto;
    grid-auto-flow: column;
    gap: 0.3em;
    white-space: nowrap;
  }
  p {
    align-self: center;
    margin: 0;
    padding: 0 1.5em;
    text-align: center;
  }
</style>
