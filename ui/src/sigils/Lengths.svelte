<script lang="ts">
  import { LENGTHS, TRIPLET } from '../lengths';
  import Button from '../sparks/Button.svelte';
  import type { Grid } from '../types/Grid';
  import type { NoteLength } from '../types/NoteLength';

  type Props = {
    /** The one that is chosen, or nothing while it is off. */
    grid: Grid | undefined;
    onlength: (length: NoteLength) => void;
    ontriplet: () => void;
  };
  /** How long a step is. The buttons go into the row that is around them. */
  const { grid, onlength, ontriplet }: Props = $props();
</script>

{#each LENGTHS as { length, name } (length)}
  {const isChosen = $derived(grid?.length === length)}
  <Button
    size="tight"
    isOn={isChosen}
    aria-pressed={isChosen}
    onclick={() => {
      onlength(length);
    }}>{name}</Button
  >
{/each}
<Button
  size="tight"
  isOn={grid?.triplet ?? false}
  aria-pressed={grid?.triplet ?? false}
  disabled={!grid}
  onclick={ontriplet}>{TRIPLET}</Button
>
