<script lang="ts">
  import StepButton from '../glyphs/StepButton.svelte';
  import type { Line } from '../grid';
  import type { Grid } from '../grid.svelte';
  import { BEAT } from '../lengths';
  import Button from '../sparks/Button.svelte';
  import { comeIntoView } from '../steer';

  type Props = { grid: Grid; line: Line; isChosen: boolean };
  const { grid, line, isChosen }: Props = $props();
  const { of, name, about, closed, cells } = $derived(line);
  const choose = () => {
    grid.choose(of);
  };
</script>

<div
  class="row"
  role="group"
  aria-label={name}
  onfocusin={choose}
  {@attach isChosen && comeIntoView}
>
  <Button isLeft hasMark={isChosen} aria-pressed={isChosen} onclick={choose}
    ><span>{name}</span>{#if about && !closed}<small>{about}</small>{/if}</Button
  >
  {#if closed}
    <p>{closed} {about}</p>
  {:else}
    {#each cells as { step, at, text, after, isLate, ...cell } (step)}
      <StepButton
        {...cell}
        label="Step {step + 1} of {name}{text}"
        isStrong={at % BEAT === 0}
        isNow={grid.isNow(step)}
        onpress={grid.hold}
        onclick={() => void grid.toggle(of, at)}
        >{#if after || isLate}<small class="more">{after ? `+${String(after)}` : 'late'}</small
          >{/if}</StepButton
      >
    {/each}
  {/if}
</div>

<style>
  div {
    display: grid;
    grid-template-columns: 8.4em repeat(16, minmax(0, 1fr));
    gap: 0.25em;
  }
  div > :global(button) {
    gap: 0;
    padding-block: 0;
  }
  span,
  small {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  span {
    line-height: 1.1;
  }
  span:has(+ small) {
    font-size: 0.82rem;
    line-height: 1;
  }
  small {
    font-size: 0.8rem;
    line-height: 1.1;
    white-space: nowrap;
    opacity: 0.8;
  }
  .more {
    font-size: 0.75rem;
    opacity: 1;
  }
  p {
    grid-column: 2 / -1;
    align-self: center;
    margin: 0;
    padding-left: 0.5em;
  }
</style>
