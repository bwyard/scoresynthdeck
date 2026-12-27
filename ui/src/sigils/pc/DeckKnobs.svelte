<script lang="ts">
  import { dialsOf } from '../../dials';
  import type { Item } from '../../device/measurements';
  import type { Placer } from '../../placing';
  import type { Session } from '../../session.svelte';
  import Knob from '../../sparks/Knob.svelte';

  type Props = { session: Session; knobs: readonly Item[]; place: Placer };
  const { session, knobs, place }: Props = $props();
  const dials = $derived(dialsOf(session.dials, knobs.length));
</script>

{#each knobs as knob, at (knob.name)}
  <div style={place(knob)}>
    <Knob
      label={knob.name}
      value={dials[at]?.value ?? 0}
      text={dials[at] && `${dials[at].name} ${dials[at].text}`}
      places={dials[at]?.choices.length}
      onchange={(value) => {
        session.turnTo(dials[at]?.knob ?? at, value);
      }}
    />
  </div>
{/each}
