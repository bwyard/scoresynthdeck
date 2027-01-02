<script lang="ts">
  import { partText } from '../../arranging';
  import { COMMANDS } from '../../commands';
  import { colourOf } from '../../parts';
  import Namer from '../../glyphs/Namer.svelte';
  import Button from '../../sparks/Button.svelte';
  import type { Session } from '../../session.svelte';
  import OtherSounds from '../../sigils/OtherSounds.svelte';
  import SongSettings from '../../sigils/SongSettings.svelte';
  import StepPages from '../../sigils/StepPages.svelte';
  import Steps from '../../sigils/Steps.svelte';
  import TopLine from '../../sigils/TopLine.svelte';

  type Props = {
    session: Session;
    /** Shows all sounds at once, where there is room for them. */
    onall?: () => void;
  };
  /** Which steps play? */
  const { session, onall }: Props = $props();

  const hint = $derived(session.calm.hint('beat', session.stepText));
  const missed = $derived(session.beating.missedBy([session.selected]));
</script>

<div>
  <TopLine {session} {hint} about={missed} where={partText(session.tape.song)}>
    <Namer
      isTight={session.grid.isFrom}
      name={session.padName(session.selected)}
      colour={colourOf(session.selected)}
      isPlaying={session.lights.isPlaying(session.selected)}
      before={{ name: COMMANDS.previousSound, go: session.commands.previousSound }}
      after={{ name: COMMANDS.nextSound, go: session.commands.nextSound }}
      all={{ name: 'All sounds', go: session.commands.sounds }}
    />
  </TopLine>
  <Steps {session} />
  {#if session.showsOthers}<OtherSounds {session} />{/if}
  <footer role="group" aria-label="Bottom bar">
    <SongSettings tape={session.tape} />
    <i></i>
    <StepPages beating={session.beating} />
    {#if onall}<Button size="tight" onclick={onall}>Show all sounds</Button>{/if}
  </footer>
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto auto;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--gap);
  }
  footer {
    display: flex;
    align-items: center;
    gap: 1rem;
  }
  i {
    flex: 1;
  }
</style>
