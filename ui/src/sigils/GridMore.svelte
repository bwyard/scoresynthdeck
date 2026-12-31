<script lang="ts">
  import MoreBox from '../glyphs/MoreBox.svelte';
  import MoreRow from '../glyphs/MoreRow.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import Swing from './Swing.svelte';

  type Props = { session: Session };
  /** What there is for the whole beat, and for the chosen row alone. */
  const { session }: Props = $props();
  const { grid, more, tape } = $derived(session);
  const line = $derived(grid.lines[grid.at]);
  const own = $derived.by(() => {
    const of = line?.of;
    if (of?.kind !== 'layer')
      return {
        name: 'Steps of this sound',
        about: 'Shorter steps, the note of each step, and the tempo',
      };
    return tape.song.layers[of.layer]?.sweep
      ? { name: 'Layers', about: 'How long it is, and when it is on' }
      : { name: 'Notes', about: 'How high, how long and how loud each note is' };
  });
</script>

<MoreBox name="More" onclose={more.close}>
  <Swing {tape} />
  <MoreRow name={line?.name ?? session.padName(session.selected)}>
    <Button onclick={grid.openRow}>{own.name}</Button>
    <span>{own.about}</span>
  </MoreRow>
</MoreBox>

<style>
  span {
    opacity: 0.85;
  }
</style>
