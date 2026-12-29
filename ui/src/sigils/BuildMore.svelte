<script lang="ts">
  import { MOST_TIMES, NAME_CHOICES, orderOf } from '../arranging';
  import MoreBox from '../glyphs/MoreBox.svelte';
  import MoreRow from '../glyphs/MoreRow.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import ChoiceBox from '../sparks/ChoiceBox.svelte';
  import OnlyHere from './OnlyHere.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { arranging, tape } = $derived(session);
  const count = $derived(orderOf(tape.song).length);
  const isArranged = $derived(tape.song.order.length > 0);
  const isChange = $derived(tape.plays === 'change');
</script>

<MoreBox name="More" onclose={session.more.close}>
  <MoreRow name="This part">
    {#if isArranged}
      <ChoiceBox
        label="Name of this part"
        choices={NAME_CHOICES}
        at={arranging.name}
        onchange={arranging.setName}
      />
    {/if}
    <Button onclick={() => session.show('layers')}>Layers</Button>
  </MoreRow>
  {#if isArranged}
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
    <MoreRow name="Play">
      <Button isOn={isChange} aria-pressed={isChange} onclick={() => tape.play('change')}
        >The change</Button
      >
      <Button disabled={!arranging.canRepeat} onclick={arranging.again}>Play it again later</Button>
    </MoreRow>
  {/if}
</MoreBox>
