<script lang="ts">
  import Closer from '../glyphs/Closer.svelte';
  import NameBox, { NAME_IT } from '../glyphs/NameBox.svelte';
  import Waveform from '../glyphs/Waveform.svelte';
  import Where from '../glyphs/Where.svelte';
  import { inRange } from '../notes';
  import { partName } from '../parts';
  import { capital } from '../paths';
  import { secondsText } from '../samples';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import SamplePlay from './SamplePlay.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { sampling, viewing } = $derived(session);
  const { cut, sample } = $derived(sampling);
  const path = $derived([
    capital(partName(session.selected)),
    session.nameFor(session.selected),
    'Change it',
  ]);
  let isNaming = $state(false);

  const START = 0;
  const END = 1;
  /** So close to a line counts as on it, in parts of the screen. */
  const NEAR = 0.06;
  const LEAST = 0.0001;
  const knobs = $derived(session.parts[session.selected]?.knobs ?? []);
  const start = $derived(knobs[START] ?? 0);
  const end = $derived(knobs[END] ?? 1);
  let dragged = $state<typeof START | typeof END | undefined>();
  /** Which of the two was held last. That one is looked at more closely. */
  let isAtEnd = $state(false);
  const marks = $derived([
    { at: viewing.shownAt(start), name: 'Start', isChosen: dragged === START },
    { at: viewing.shownAt(end), name: 'End', isChosen: dragged === END },
  ]);

  $effect(() => {
    if (sample) void viewing.show(sample.id, sample.seconds);
  });

  const drag = (right: number) => {
    const place = viewing.placeAt(right);
    if (dragged === START) session.turnTo(START, inRange(place, 0, end - LEAST));
    if (dragged === END) session.turnTo(END, inRange(place, start + LEAST, 1));
  };
  const take = (right: number) => {
    const [toStart, toEnd] = [start, end].map((at) => Math.abs(viewing.shownAt(at) - right));
    if (toStart === undefined || toEnd === undefined) return;
    if (Math.min(toStart, toEnd) > NEAR && !viewing.isAll) return;
    dragged = toStart < toEnd ? START : END;
    isAtEnd = dragged === END;
    drag(right);
  };
</script>

<div class="page">
  <Where news={session.news} {path} next={isNaming ? NAME_IT : 'Drag Start and End'}>
    {#if cut && !isNaming}
      <Button
        disabled={sample?.isMissing}
        onclick={() => {
          session.hearPart(session.selected);
        }}>Hear it</Button
      >
      <Button disabled={sample?.isMissing} onclick={() => session.show('chop')}>Cut it up</Button>
    {/if}
    <Button onclick={() => session.show('sampler')}>◀ Sampler</Button>
  </Where>
  {#if isNaming && sample}
    <NameBox
      label="Name of this sample"
      name={sample.name}
      done="Take this name"
      ondone={(name) => {
        isNaming = false;
        void sampling.rename(name);
      }}
      onback={() => {
        isNaming = false;
      }}
    />
  {:else if cut && sample?.isMissing}
    <p>
      The file of {sample.name} is gone, so it makes no sound. Everything that was played with it is still
      in the song. Open the same file again, and it is back everywhere.
    </p>
    <Button onclick={() => session.show('files')}>Open a sample</Button>
  {:else if cut && sample}
    <section aria-label="The sample">
      <Waveform
        label="Drag Start and End of this sample"
        outline={viewing.outline}
        {marks}
        range={[viewing.shownAt(start), viewing.shownAt(end)]}
        ondown={take}
        onmove={drag}
        onlift={() => {
          dragged = undefined;
        }}
      />
      <div>
        <Closer {viewing} around={isAtEnd ? end : start} />
        <small>{secondsText((end - start) * sample.seconds)}</small>
        {#if sample.isChanged}<small>Its file was changed</small>{/if}
      </div>
    </section>
    <SamplePlay
      {session}
      {cut}
      onname={() => {
        isNaming = true;
      }}
    />
  {:else}
    <p>This plays no sample. Hit another pad, or pick one in My samples.</p>
  {/if}
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--gap);
    min-height: 0;
  }
  section {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 0.5em;
    min-height: 0;
  }
  div div {
    display: grid;
    align-content: center;
    gap: 0.3em;
    text-align: center;
  }
  small {
    font-size: 0.9em;
    max-width: 7em;
  }
  p {
    align-self: center;
    margin: 0;
    padding: 0 2em;
    text-align: center;
  }
</style>
