<script lang="ts">
  import ChoiceBox from '../sparks/ChoiceBox.svelte';
  import { chosenAt, middleOf, type Slider } from '../dials';
  import NumberBox from '../sparks/NumberBox.svelte';
  import RangeBox from '../sparks/RangeBox.svelte';

  type Props = { slider: Slider; onchange: (value: number) => void };
  const { slider, onchange }: Props = $props();
  const { name, ends, choices, value, text } = $derived(slider);

  const STEPS = 100;
  const isList = $derived(choices.length > 0);
  const place = $derived(isList ? chosenAt(choices, value) : Math.round(value * STEPS));
  const change = (next: number) => {
    onchange(isList ? middleOf(choices, next) : next / STEPS);
  };
</script>

<div class="slider">
  <span>{name}</span>
  <strong>
    {#if isList}
      <ChoiceBox label="{name}, by name" {choices} at={place} onchange={change} />
    {:else}
      <NumberBox label={name} value={place} least={0} most={STEPS} onchange={change} />
    {/if}
  </strong>
  <RangeBox
    label={name}
    value={place}
    least={0}
    most={isList ? choices.length - 1 : STEPS}
    {text}
    onchange={change}
  />
  <span class="ends"><span>{ends[0]}</span><span>{ends[1]}</span></span>
</div>

<style>
  .slider {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    align-content: center;
    gap: 0.15rem;
    font-size: 0.75rem;
    white-space: nowrap;
  }
  strong {
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--accent);
  }
  .ends {
    display: flex;
    justify-content: space-between;
    min-height: 1.2em;
    font-size: 0.68rem;
    opacity: 0.75;
  }
</style>
