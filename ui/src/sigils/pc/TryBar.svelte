<script lang="ts">
  import { COMPARED } from '../../device/chosen';
  import { PLANNED } from '../../device/decks';
  import { LAYOUTS } from '../../device/layouts';
  import Button from '../../sparks/Button.svelte';
  import type { Trying } from '../../trying.svelte';

  type Props = { trying: Trying; onmeasure: () => void; ondone: () => void };
  const { trying, onmeasure, ondone }: Props = $props();

  const centimetres = (millimetres: number) => String(Math.round(millimetres) / 10);
  const { deck, layout, isPlanned } = $derived(trying);
  const lines = $derived([
    {
      name: `${layout.title}:`,
      words: isPlanned ? layout.words : `A, B and C are only there for ${String(PLANNED)} inch.`,
    },
    {
      name: `${String(deck.panel.inches)} inch:`,
      words: `The case is ${centimetres(deck.width)} by ${centimetres(deck.height)} cm. ${
        isPlanned
          ? 'This is the size we plan to build.'
          : 'Only to compare. Its keys and pads are a little smaller, and it has no sliders.'
      }`,
    },
  ]);
</script>

<div class="choices">
  <div class="group" role="group" aria-label="Places of the buttons">
    <span aria-hidden="true">Buttons</span>
    {#each LAYOUTS as { id, title } (id)}
      <Button
        size="small"
        aria-label="Buttons {title}"
        isOn={layout.id === id}
        aria-pressed={layout.id === id}
        disabled={!isPlanned && id !== layout.id}
        onclick={() => {
          trying.change({ layout: id });
        }}>{title}</Button
      >
    {/each}
  </div>
  <div class="group" role="group" aria-label="Size of the screen">
    <span aria-hidden="true">Size</span>
    {#each COMPARED as { panel }, at (panel.inches)}
      <Button
        size="small"
        isOn={at === trying.size}
        aria-pressed={at === trying.size}
        onclick={() => {
          trying.change({ size: at });
        }}>{panel.inches} inch</Button
      >
    {/each}
    <Button
      size="small"
      isOn={trying.isTrueSize}
      aria-pressed={trying.isTrueSize}
      onclick={() => {
        trying.change({ isTrueSize: !trying.isTrueSize });
      }}>True size</Button
    >
    {#if trying.isTrueSize}
      <Button size="small" onclick={onmeasure}>Measure again</Button>
    {/if}
  </div>
  <div class="group">
    <Button size="small" disabled={trying.isStart} onclick={trying.reset}>Back to the start</Button>
    <Button size="small" onclick={ondone}>Done</Button>
  </div>
</div>
<div class="words" aria-live="polite">
  {#each lines as { name, words }, line (line)}
    <p><b>{name}</b> {words}</p>
  {/each}
</div>

<style>
  .choices,
  .group {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    align-items: center;
    gap: 6px;
    font-size: 13px;
  }
  .choices {
    gap: 6px 24px;
  }
  p {
    margin: 0;
    font-size: 13px;
    text-align: center;
  }
</style>
