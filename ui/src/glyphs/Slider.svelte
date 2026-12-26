<script lang="ts">
  import ChoiceBox from '../sparks/ChoiceBox.svelte';
  import { chosenAt, middleOf, optionsOf, type Slider } from '../dials';
  import NumberBox from '../sparks/NumberBox.svelte';
  import RangeBox from '../sparks/RangeBox.svelte';

  type Props = { slider: Slider; onchange: (value: number) => void };
  const { slider, onchange }: Props = $props();
  const { name, ends, choices, value, text } = $derived(slider);
  const { options, count } = $derived(optionsOf(slider));

  const STEPS = 100;
  const place = $derived(Math.round(value * STEPS));
  const change = (next: number) => {
    onchange(next / STEPS);
  };
</script>

<div class="slider">
  <span>{name}</span>
  {#if choices.length > 0}
    <strong class="list">
      <ChoiceBox
        label={name}
        choices={options}
        at={chosenAt(choices, value)}
        onchange={(at) => {
          onchange(middleOf(choices, at));
        }}
      />
    </strong>
    <span class="ends">{count} to pick from</span>
  {:else}
    <strong>
      <NumberBox label={name} value={place} least={0} most={STEPS} onchange={change} />
    </strong>
    <RangeBox label={name} value={place} least={0} most={STEPS} {text} onchange={change} />
    <span class="ends"><span>{ends[0]}</span><span>{ends[1]}</span></span>
  {/if}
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
  /* Small enough for a name like Loudness. */
  .list {
    font-size: 0.75rem;
  }
  .list > :global(select) {
    width: 100%;
    min-height: 2rem;
  }
  .ends {
    display: flex;
    justify-content: space-between;
    min-height: 1.2em;
    font-size: 0.68rem;
    opacity: 0.75;
  }
</style>
