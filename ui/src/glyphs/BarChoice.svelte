<script lang="ts">
  import Button from '../sparks/Button.svelte';

  type Props = { count: number; bar: number; onchoose: (bar: number) => void };
  const { count, bar, onchoose }: Props = $props();

  const MOST_AT_ONCE = 4;
  const first = $derived(bar - (bar % MOST_AT_ONCE));
  const shown = $derived(
    Array.from({ length: Math.min(count - first, MOST_AT_ONCE) }, (_, at) => first + at),
  );
</script>

{#if count > 1}
  <span role="group" aria-label="Which bar">
    Bar
    {#if count > MOST_AT_ONCE}
      <Button
        aria-label="Bars before"
        disabled={first === 0}
        onclick={() => {
          onchoose(first - MOST_AT_ONCE);
        }}>◀</Button
      >
    {/if}
    {#each shown as one (one)}
      <Button
        isOn={one === bar}
        aria-label="Bar {one + 1}"
        aria-pressed={one === bar}
        onclick={() => {
          onchoose(one);
        }}>{one + 1}</Button
      >
    {/each}
    {#if count > MOST_AT_ONCE}
      <Button
        aria-label="More bars"
        disabled={first + MOST_AT_ONCE >= count}
        onclick={() => {
          onchoose(first + MOST_AT_ONCE);
        }}>▶</Button
      >
    {/if}
  </span>
{/if}

<style>
  span {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    white-space: nowrap;
  }
  span > :global(button) {
    min-width: 44px;
  }
</style>
