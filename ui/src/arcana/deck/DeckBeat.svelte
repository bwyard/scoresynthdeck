<script lang="ts">
  import { soundPath } from '../../paths';
  import { PIANO } from '../../parts';
  import type { Session } from '../../session.svelte';
  import SongSettings from '../../sigils/SongSettings.svelte';
  import Steps from '../../sigils/Steps.svelte';
  import Where from '../../glyphs/Where.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const isPiano = $derived(session.selected === PIANO);
  /** Only the computer has a list under the screen. */
  const picker = $derived(session.device ? 'Knob 1' : 'Knob 1 or the list Pad');
</script>

<div>
  <Where
    message={session.message}
    path={[...soundPath(session), 'Beat']}
    next={isPiano ? 'Tap a lit step to take it away' : 'Each pad is one step'}
  />
  <Steps {session} />
  <section>
    <strong>{session.nameFor(session.selected)}</strong>
    <p>Hit the pads where you want to hear it. {picker} picks another.</p>
    <SongSettings tape={session.tape} />
  </section>
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr) 236px;
    gap: 0.5rem 1rem;
  }
  section {
    display: grid;
    align-content: space-between;
    justify-items: start;
  }
  strong {
    font-size: 1.5rem;
    line-height: 1.1;
    color: var(--accent);
  }
  p {
    margin: 0;
    font-size: 1rem;
    line-height: 1.25;
  }
</style>
