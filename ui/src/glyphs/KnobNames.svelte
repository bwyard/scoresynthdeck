<script lang="ts">
  import { type KnobName, lastFree } from '../device/knob-names';

  type Props = { knobs: readonly KnobName[]; isNoting: boolean; hasFrame: boolean };
  const { knobs, isNoting, hasFrame }: Props = $props();
  const free = $derived(isNoting ? lastFree(knobs) : undefined);
</script>

<div class={{ knobs: true, framed: hasFrame }}>
  {#each knobs as { name, width, dial } (name)}
    <span class={{ free: name === free }} style:flex-basis="{width}%"
      >{#if dial}{dial.isPlainAlone ? '' : dial.name}
        <b>{dial.text}</b>{:else if name === free}<small aria-hidden="true">Click notes on</small
        >{/if}</span
    >
  {/each}
</div>

<style>
  .knobs {
    display: flex;
    gap: 0.7rem;
    padding: 0 0.75rem;
    white-space: nowrap;
    text-align: center;
  }
  .framed {
    margin: 0 0.75rem;
    padding: 0.2rem 0.6rem;
    border: 2px solid var(--accent);
    border-radius: 8px;
  }
  span {
    flex-shrink: 9;
  }
  span:has(b) {
    flex-shrink: 1;
    min-width: max-content;
  }
  span:first-child {
    text-align: left;
  }
  b,
  small {
    color: var(--accent);
  }
  .free[class] {
    container-type: inline-size;
    text-align: right;
  }
  small {
    display: none;
    font-size: 0.875rem;
  }
  @container (min-width: 6.5rem) {
    small {
      display: inline;
    }
  }
</style>
