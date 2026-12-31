<script lang="ts">
  import { LONGEST_NAME, orderOf, partNote, placeWords, titleOf } from '../../arranging';
  import { COMMANDS } from '../../commands';
  import NameBox from '../../glyphs/NameBox.svelte';
  import TitleButton from '../../glyphs/TitleButton.svelte';
  import type { Session } from '../../session.svelte';
  import TopLine from '../../sigils/TopLine.svelte';
  import Button from '../../sparks/Button.svelte';
  import Scroll from '../../sparks/Scroll.svelte';

  type Props = { session: Session };
  /** Which part, and in what order? */
  const { session }: Props = $props();
  const { tape, arranging, more } = $derived(session);
  const isTyping = $derived(more.box === 'ownName');
  const order = $derived(orderOf(tape.song));
  const isArranged = $derived(tape.song.order.length > 0);
  const places = $derived(
    order.map((place, at) => ({
      ...placeWords(tape.song, place, at),
      note: at === tape.waiting ? 'at the next bar' : partNote(tape.song, at),
      isChosen: at === arranging.at,
      hasMark: at === tape.waiting || at === tape.place,
    })),
  );
  const plays = [
    { name: 'This part', what: 'part' },
    { name: 'Whole song', what: 'whole' },
  ] as const;
  const pick = (at: number) => {
    session.calm.use('build');
    void arranging.pick(at);
  };
</script>

<div class={{ typing: isTyping }}>
  <TopLine
    {session}
    about={tape.plays === 'change' ? 'Plays only the change' : undefined}
    hint={isArranged ? session.calm.hint('build', 'Touch a part to open it') : undefined}
  >
    <TitleButton
      name={titleOf(tape.song, tape.song.open)}
      opens="Name of this part"
      hasList
      onclick={() => {
        more.open('name');
      }}
    />
  </TopLine>
  <Scroll columns={4} name="All parts">
    {#each places as { title, note, name, isChosen, hasMark }, at (at)}
      <Button
        isOn={isChosen}
        {hasMark}
        aria-pressed={isChosen}
        aria-label={name}
        note={note || undefined}
        {@attach (part: HTMLElement) => {
          if (isTyping && isChosen) part.scrollIntoView({ block: 'nearest' });
        }}
        onclick={() => {
          pick(at);
        }}><b>{at + 1} {title}</b></Button
      >
    {/each}
  </Scroll>
  {#if isTyping}
    <!-- Letters for one part are not for the next one that somebody touches. -->
    {#key tape.song.open}
      <NameBox
        label="Own name"
        name={arranging.ownName ?? ''}
        longest={LONGEST_NAME}
        done="Take this name"
        ondone={(name) => {
          void arranging.setOwnName(name);
          more.close();
        }}
        onback={() => {
          more.open('name');
        }}
      />
    {/key}
  {:else}
    {#if !isArranged}
      <p>
        This loop is your first part. Copy it, change the copy, and you have a verse and a chorus.
        Add gives you an empty part.
      </p>
    {/if}
    <footer role="group" aria-label="Bottom bar">
      {#if isArranged}
        <span>Play</span>
        {#each plays as { name, what } (what)}
          {const isOn = $derived(tape.plays === what)}
          <Button {isOn} aria-pressed={isOn} onclick={() => tape.play(what)}>{name}</Button>
        {/each}
      {/if}
      <i></i>
      <Button onclick={() => session.show('grid')}>{COMMANDS.beat}</Button>
      <Button disabled={!arranging.canAdd} onclick={arranging.add}>Add</Button>
      <Button disabled={!arranging.canAdd} onclick={arranging.copy}>Copy</Button>
      {#if isArranged}
        <Button disabled={order.length === 1} onclick={arranging.remove}>Take out</Button>
      {/if}
    </footer>
  {/if}
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto auto;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--gap);
    min-height: 0;
  }
  /* As large as there is room for. When there are many, the list goes on below. */
  div > :global([data-scrolls]) {
    grid-auto-rows: minmax(3.4em, 1fr);
    align-content: stretch;
    max-height: 100%;
    gap: 0.5em;
  }
  div > :global([data-scrolls] small) {
    font-size: 0.85rem;
  }
  /* The parts stay in view above the letters. */
  .typing {
    grid-template-rows: auto minmax(3.4em, 1fr) auto;
  }
  b {
    font-size: 1.15rem;
    font-weight: 600;
  }
  footer {
    display: flex;
    align-items: center;
    gap: 0.5em;
  }
  footer > :global(button) {
    min-height: var(--touch);
  }
  span {
    opacity: 0.7;
  }
  i {
    flex: 1;
  }
  p {
    margin: 0;
  }
</style>
