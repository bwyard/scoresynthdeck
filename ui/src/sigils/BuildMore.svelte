<script lang="ts">
  import { isArranged, MOST_TIMES, orderOf } from '../arranging';
  import MoreBox from '../glyphs/MoreBox.svelte';
  import MoreRow from '../glyphs/MoreRow.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import OnlyHere from './OnlyHere.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { arranging, tape } = $derived(session);
  const count = $derived(orderOf(tape.song).length);
  const hasOrder = $derived(isArranged(tape.song));
  const hasChange = $derived(session.shows('The change'));
  const hasAgain = $derived(session.shows('Play it again later'));
  const isChange = $derived(tape.plays === 'change');
</script>

<MoreBox name="More" onclose={session.more.close}>
  <MoreRow name="This part">
    <Button onclick={() => session.show('layers')}>Layers</Button>
  </MoreRow>
  {#if hasOrder}
    <MoreRow name="Place">
      <Button disabled={arranging.at === 0} onclick={() => arranging.moveBy(-1)}>◀ Earlier</Button>
      <Button disabled={arranging.at === count - 1} onclick={() => arranging.moveBy(1)}
        >Later ▶</Button
      >
      <Button disabled={arranging.times === 1} onclick={() => arranging.timesBy(-1)}
        >Less often</Button
      >
      <Button disabled={arranging.times === MOST_TIMES} onclick={() => arranging.timesBy(1)}
        >More often</Button
      >
    </MoreRow>
    {#if arranging.hasOthers}<OnlyHere {session} />{/if}
    {#if hasChange || hasAgain}
      <MoreRow name="Play">
        {#if hasChange}
          <Button isOn={isChange} aria-pressed={isChange} onclick={() => tape.play('change')}
            >The change</Button
          >
        {/if}
        {#if hasAgain}
          <Button disabled={!arranging.canRepeat} onclick={arranging.again}
            >Play it again later</Button
          >
        {/if}
      </MoreRow>
    {/if}
  {/if}
</MoreBox>
