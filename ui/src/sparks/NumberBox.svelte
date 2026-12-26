<script lang="ts">
  import { inRange } from '../notes';

  type Props = {
    label: string;
    value: number;
    least: number;
    most: number;
    onchange: (value: number) => void;
  };
  const { label, value, least, most, onchange }: Props = $props();

  const take = (box: HTMLInputElement) => {
    const typed = box.valueAsNumber;
    const next = Number.isNaN(typed) ? value : inRange(Math.round(typed), least, most);
    box.value = String(next);
    if (next !== value) onchange(next);
  };
</script>

<input
  type="number"
  aria-label="{label}, exact"
  title="Click to type a number from {least} to {most}"
  min={least}
  max={most}
  {value}
  onfocus={(event) => {
    event.currentTarget.select();
  }}
  onkeydown={(event) => {
    // What is typed here plays no keys or pads.
    event.stopPropagation();
    if (event.key === 'Escape') event.currentTarget.value = String(value);
    if (event.key === 'Enter' || event.key === 'Escape') event.currentTarget.blur();
  }}
  onchange={(event) => {
    take(event.currentTarget);
  }}
/>

<style>
  input {
    appearance: textfield;
    width: 3.2rem;
    padding: 0 0.3rem;
    font: inherit;
    color: inherit;
    background: var(--button);
    border: 1px solid #6a6375;
    border-radius: 5px;
    user-select: text;
  }
  /* The words of the deck are larger, and Linux does not make a `rem` larger with them. */
  :global(.device) input {
    width: 3.8em;
  }
  input::-webkit-inner-spin-button {
    appearance: none;
  }
</style>
