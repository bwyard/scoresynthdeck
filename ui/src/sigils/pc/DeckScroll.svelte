<script lang="ts">
  import type { Item } from '../../device/measurements';
  import type { Placer } from '../../placing';
  import type { Session } from '../../session.svelte';
  import ScrollKnob from '../../sparks/ScrollKnob.svelte';

  type Props = { session: Session; knob: Item; place: Placer };
  /** Does what the arrows up and down and OK do. */
  const { session, knob, place }: Props = $props();
</script>

<ScrollKnob
  label={knob.name}
  style={place(knob)}
  onturn={(way) => {
    session.pressButton(way);
  }}
  onpress={() => {
    session.arrows.press('ok');
  }}
  onletgo={() => {
    session.arrows.letGo('ok');
  }}
  onforget={session.arrows.forget}
  onclick={() => {
    session.pressButton('ok');
  }}
/>
