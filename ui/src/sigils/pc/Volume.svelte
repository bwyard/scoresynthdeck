<script lang="ts">
  import type { Session } from '../../session.svelte';
  import RangeBox from '../../sparks/RangeBox.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const STEPS = 100;
  const { name, value, text } = $derived(session.master.dial);
</script>

<div title="How loud everything is">
  <span>{name}</span>
  <RangeBox
    label={name}
    value={Math.round(value * STEPS)}
    least={0}
    most={STEPS}
    onchange={(next) => {
      session.master.turnTo(next / STEPS);
    }}
  />
  <b>{text}</b>
</div>

<style>
  /* The slider gets smaller where there is less room beside it. */
  div {
    flex: 0 1 12.5rem;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) 1.8rem;
    align-items: center;
    gap: 0.5rem;
  }
  b {
    color: var(--accent);
    text-align: right;
  }
</style>
