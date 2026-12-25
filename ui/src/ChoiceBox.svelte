<script lang="ts">
  import type { Choice } from './types/Choice';

  type Props = {
    label: string;
    choices: readonly Choice[];
    at: number;
    onchange: (at: number) => void;
  };
  const { label, choices, at, onchange }: Props = $props();
</script>

<select
  aria-label="{label}, by name"
  value={at}
  onkeydown={(event) => {
    event.stopPropagation();
  }}
  onchange={(event) => {
    onchange(Number(event.currentTarget.value));
    // So that the computer keys play the piano again.
    event.currentTarget.blur();
  }}
>
  {#each choices as { name }, place (place)}
    <option value={place}>{name}</option>
  {/each}
</select>

<style>
  select {
    appearance: none;
    max-width: 100%;
    padding: 0 0.3rem;
    font: inherit;
    color: inherit;
    text-overflow: ellipsis;
    background: var(--button);
    border: 1px solid #6a6375;
    border-radius: 5px;
  }
</style>
