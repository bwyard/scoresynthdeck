<script lang="ts">
  import Closer from '../glyphs/Closer.svelte';
  import Waveform from '../glyphs/Waveform.svelte';
  import Where from '../glyphs/Where.svelte';
  import { secondsText } from '../samples';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { chopping, sampling, viewing } = $derived(session);
  const { sample } = $derived(sampling);

  const WAYS = [
    { way: 'hits', name: 'At its hits' },
    { way: 'equal', name: 'Equal parts' },
    { way: 'hand', name: 'By hand' },
  ] as const;
  /** So close to a line counts as on it, in parts of the screen. */
  const NEAR = 0.025;

  $effect(() => {
    if (!sample || sample.isMissing) return;
    void viewing.show(sample.id, sample.seconds);
    void chopping.begin();
  });

  const lines = $derived(chopping.pieces.map(({ from }) => viewing.shownAt(from)));
  const marks = $derived(
    lines.map((at, line) => ({ at, name: String(line + 1), isChosen: line === chopping.chosen })),
  );
  const piece = $derived(chopping.pieces[chopping.chosen]);
  const range = $derived(
    piece && ([viewing.shownAt(piece.from), viewing.shownAt(piece.to)] as const),
  );
  const [dial] = $derived(chopping.dials);
  const count = $derived(chopping.pieces.length);
  const [first, last] = $derived(chopping.onPads);

  const goTo = (at: number) => {
    chopping.choose(at);
    void viewing.comeTo(chopping.pieces[at]?.from ?? 0);
  };
  const down = (right: number) => {
    const distances = lines.map((at) => Math.abs(at - right));
    const nearest = distances.indexOf(Math.min(...distances));
    if ((distances[nearest] ?? 1) < NEAR) {
      chopping.hold(nearest);
      return;
    }
    const place = viewing.placeAt(right);
    if (chopping.way === 'hand') chopping.cutAt(place);
    else
      chopping.choose(
        Math.max(
          chopping.pieces.findLastIndex(({ from }) => from <= place),
          0,
        ),
      );
  };
</script>

<div class="page">
  <Where
    news={session.news}
    path={['Cut up', sample?.name]}
    next="Touch a piece to hear it. Drag a line to move it"
  >
    <Button disabled={!chopping.canUndo} onclick={chopping.undo}>Undo line</Button>
    <Button onclick={() => session.show('sample')}>Back to it</Button>
  </Where>
  {#if sample && !sample.isMissing}
    <section class="seen" aria-label="The sample">
      <Waveform
        label="Touch a piece, or drag a line"
        outline={viewing.outline}
        {marks}
        {range}
        ondown={down}
        onmove={(right) => {
          chopping.drag(viewing.placeAt(right));
        }}
        onlift={chopping.letGo}
      />
      <Closer {viewing} around={piece?.from ?? 0} />
    </section>
    <section class="ways" aria-label="How to cut it">
      {#each WAYS as { way, name } (way)}
        <Button
          size="tight"
          isOn={chopping.way === way}
          aria-pressed={chopping.way === way}
          onclick={() => chopping.setWay(way)}>{name}</Button
        >
      {/each}
      {#if dial}
        <span role="group" aria-label={dial.name}>
          <Button
            size="tight"
            aria-label={`${dial.name}: fewer`}
            onclick={() => chopping.turnBy(dial.knob, -1)}>−</Button
          >
          <b><small>{dial.name}</small>{dial.text}</b>
          <Button
            size="tight"
            aria-label={`${dial.name}: more`}
            onclick={() => chopping.turnBy(dial.knob, 1)}>+</Button
          >
        </span>
      {:else}
        <span></span>
      {/if}
    </section>
    <section class="pieces" aria-label="This piece">
      <span role="group" aria-label="Piece">
        <Button
          size="tight"
          aria-label="Piece before"
          disabled={chopping.chosen === 0}
          onclick={() => {
            goTo(chopping.chosen - 1);
          }}>◀</Button
        >
        <b
          ><small>{piece ? secondsText((piece.to - piece.from) * sample.seconds) : ''}</small
          >{chopping.chosen + 1} of {count}</b
        >
        <Button
          size="tight"
          aria-label="Next piece"
          disabled={chopping.chosen >= count - 1}
          onclick={() => {
            goTo(chopping.chosen + 1);
          }}>▶</Button
        >
      </span>
      <Button size="tight" disabled={chopping.chosen === 0} onclick={chopping.removeLine}
        >Take line away</Button
      >
      <Button
        size="tight"
        isOn={chopping.isAlone}
        aria-pressed={chopping.isAlone}
        onclick={chopping.toggleAlone}>One at a time</Button
      >
      <Button
        size="tight"
        disabled={sampling.isBusy}
        onclick={async () => {
          if (await chopping.putOnPads()) session.commands.back();
        }}
        >{count > 16
          ? `Put ${String(first)} to ${String(last)} on pads`
          : 'Put on the pads'}</Button
      >
    </section>
  {:else}
    <p>There is no sample to cut. Pick one in My samples first.</p>
  {/if}
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto auto;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--gap);
    min-height: 0;
  }
  section {
    display: grid;
    gap: var(--gap);
    min-height: 0;
  }
  .seen {
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 0.5em;
  }
  .ways,
  .pieces {
    grid-auto-rows: var(--touch);
  }
  .ways {
    grid-template-columns: 1fr 1fr 1fr 1.6fr;
  }
  .pieces {
    grid-template-columns: 1.3fr 1fr 1fr 1.3fr;
  }
  span {
    display: grid;
    grid-template-columns: 1fr 1.5fr 1fr;
    align-items: stretch;
    text-align: center;
  }
  b {
    align-self: center;
    line-height: 1.3;
    white-space: nowrap;
  }
  small {
    display: block;
    font-size: 0.9em;
    font-weight: normal;
  }
  p {
    margin: 0;
    align-self: center;
    text-align: center;
  }
</style>
