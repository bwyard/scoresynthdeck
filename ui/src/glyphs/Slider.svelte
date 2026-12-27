<script lang="ts">
  import ChoiceBox from '../sparks/ChoiceBox.svelte';
  import { chosenAt, middleOf, optionsOf, type Slider } from '../dials';
  import NumberBox from '../sparks/NumberBox.svelte';
  import RangeBox from '../sparks/RangeBox.svelte';

  type Props = { slider: Slider; onchange: (value: number) => void };
  const { slider, onchange }: Props = $props();
  const { name, ends, choices, value, text } = $derived(slider);
  const { options, count } = $derived(optionsOf(slider));
  const chosen = $derived(chosenAt(choices, value));
  const chosenName = $derived(options.find(({ at }) => at === chosen)?.name);

  const most = $derived(slider.most ?? 100);
  const place = $derived(Math.round(value * most));
  const change = (next: number) => {
    onchange(next / most);
  };
</script>

<div class="slider">
  <span>{name}</span>
  {#if choices.length > 0}
    <strong class="list">
      <ChoiceBox
        label={name}
        choices={options}
        at={chosen}
        onchange={(at) => {
          onchange(middleOf(choices, at));
        }}
      />
      <!-- A list shows one line only, and cuts what is longer. -->
      <span aria-hidden="true">{chosenName}</span>
    </strong>
    <span class="ends">{count} to pick from</span>
  {:else}
    <strong>
      <NumberBox label={name} value={place} least={0} {most} onchange={change} />
    </strong>
    <RangeBox label={name} value={place} least={0} {most} {text} onchange={change} />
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
    display: grid;
    align-items: center;
    font-size: 0.75rem;
  }
  .list > * {
    grid-area: 1 / 1;
  }
  .list > span {
    padding: 0 1.4em 0 0.4rem;
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    line-height: 1.15;
    white-space: normal;
    text-wrap: balance;
    pointer-events: none;
  }
  .list > :global(select) {
    grid-area: 1 / 1;
    width: 100%;
    min-height: 2rem;
    /* Only the words, not the arrow beside them. */
    -webkit-text-fill-color: transparent;
  }
  .list :global(option) {
    -webkit-text-fill-color: currentColor;
  }
  .ends {
    display: flex;
    justify-content: space-between;
    min-height: 1.2em;
    font-size: 0.68rem;
    opacity: 0.75;
  }
</style>
