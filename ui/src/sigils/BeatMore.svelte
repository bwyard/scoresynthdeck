<script lang="ts">
  import MoreBox from '../glyphs/MoreBox.svelte';
  import MoreRow from '../glyphs/MoreRow.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import OtherSounds from './OtherSounds.svelte';
  import StepLength from './StepLength.svelte';
  import Swing from './Swing.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const isShown = $derived(session.showsOthers);
</script>

<MoreBox name="More" onclose={session.more.close}>
  <Swing tape={session.tape} />
  <MoreRow name="A step is">
    <StepLength beating={session.beating} />
    <span>{session.stepText}</span>
  </MoreRow>
  {#if session.shows('Show them on the steps')}
    <MoreRow name="Other sounds">
      <Button
        isOn={isShown}
        aria-pressed={isShown}
        onclick={() => {
          session.calm.toggle('other sounds');
        }}>Show them on the steps</Button
      >
    </MoreRow>
  {/if}
  <OtherSounds {session} />
</MoreBox>

<style>
  span {
    opacity: 0.85;
  }
</style>
