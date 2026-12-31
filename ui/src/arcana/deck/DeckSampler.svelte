<script lang="ts">
  import PageList from '../../glyphs/PageList.svelte';
  import Where from '../../glyphs/Where.svelte';
  import { cutOf } from '../../samples';
  import type { Session } from '../../session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const isSample = $derived(cutOf(session.parts[session.selected]) !== undefined);
  const pages = $derived([
    {
      name: 'Record a sample',
      note: 'From the microphone',
      open: () => session.show('record'),
    },
    { name: 'Open a sample', note: 'From a sound file', open: () => session.show('files') },
    {
      name: 'Change this sample',
      note: isSample
        ? `Or cut up ${session.nameFor(session.selected) ?? 'it'}`
        : 'Hit a pad with a sample first',
      isOff: !isSample,
      open: () => session.show('sample'),
    },
    { name: 'Drum kits', note: 'All 16 pads at once', open: () => session.show('kits') },
  ]);
  const LATER = ['Record from a cable', 'Record the deck itself'];
</script>

<div>
  <Where news={session.news} path={['Sampler']} next="Record, open or cut up a sound" />
  <PageList label="All of the sampler" {pages} later={LATER} />
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.5rem;
    min-height: 0;
  }
</style>
