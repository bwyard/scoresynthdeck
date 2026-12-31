<script lang="ts">
  import PageList from '../../glyphs/PageList.svelte';
  import Where from '../../glyphs/Where.svelte';
  import { RELEASES } from '../../releases';
  import { playingNote } from '../../repeating.svelte';
  import type { Session } from '../../session.svelte';
  import { PAGES } from '../../settings';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { gear, looks, midi, clicks, concert, sharing, showing, stage, tape } = $derived(session);

  const isAutomatic = $derived(gear.speaker === null && gear.microphone === null);

  const jobs = $derived(
    midi.count > 0 ? `${String(midi.count)} with a job` : 'Give each of them a job',
  );

  /** What is chosen now, or what the page is for. */
  const now = $derived({
    gear: isAutomatic ? 'Both automatic' : 'Chosen by you',
    looks: `${looks.colour} on ${looks.ground}`,
    pad: 'What each of the 16 plays',
    buttons: 'What each of them does',
    easy: playingNote(session.easy.text, session.repeating.text, session.talking.text) || 'Off',
    news: `This is version ${RELEASES[0]?.version ?? '?'}`,
    licences: 'Whose work is in here',
    midi: sharing.way === 'off' ? jobs : sharing.text,
    live: stage.text || 'Save nothing, lock, and Panic',
    show: concert.text,
    shows: showing.text,
    tapping: `Tap it or nudge it. It is ${String(Math.round(tape.song.tempo))}`,
    clicks: clicks.isOn ? 'On' : 'Off',
  });
</script>

<div>
  <Where news={session.news} path={['Menu', 'Settings']} next="What do you want to change?" />
  <PageList
    label="All settings"
    pages={PAGES.map(({ side, name }) => ({
      name,
      note: now[side],
      open: () => session.show(side),
    }))}
  />
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.5rem;
    min-height: 0;
  }
</style>
