<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Slider } from '../dials';
  import Button from '../sparks/Button.svelte';
  import Knob from '../sparks/Knob.svelte';

  type Props = {
    name: string;
    /** What its knobs are called together. */
    knobsName: string;
    sliders: readonly Slider[];
    onturn: (at: number, value: number) => unknown;
    isChosen: boolean;
    /** With it, the name is a button, and whoever takes hold of a knob chooses the card too. */
    onchoose?: () => void;
    /** Whether the values are here too, and not only under the screen. */
    hasTexts?: boolean;
    /** Which ones the knobs under the screen turn, when that is not all of them. */
    isInHand?: (at: number) => boolean;
    /** What else there is to choose, under the knobs. */
    children?: Snippet;
  };
  /** A few knobs that belong together. */
  const {
    name,
    knobsName,
    sliders,
    onturn,
    isChosen,
    onchoose,
    hasTexts = false,
    isInHand = () => false,
    children,
  }: Props = $props();
</script>

<section aria-label={name} class={{ chosen: isChosen, named: onchoose }}>
  {#if onchoose}
    <Button size="tight" isLeft aria-pressed={isChosen} onclick={onchoose}>{name}</Button>
  {/if}
  <div class="knobs" role="group" aria-label={knobsName} onfocusin={onchoose}>
    {#each sliders as slider, at (at)}
      <div class={['knob', { held: isInHand(at) }]}>
        <div>
          <Knob
            label={slider.name}
            value={slider.value}
            text={slider.text}
            places={slider.choices.length}
            onchange={(value) => onturn(at, value)}
          />
        </div>
        <span>{slider.name}</span>
        {#if hasTexts}<b>{slider.text}</b>{/if}
      </div>
    {/each}
  </div>
  {@render children?.()}
</section>

<style>
  section {
    position: relative;
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto;
    gap: 0.4em;
    min-height: 0;
    padding: 0.4em 0.6em;
    overflow-y: auto;
    border: 2px solid transparent;
    border-radius: 12px;
    background: #2b2833;
  }
  .chosen {
    border-color: var(--accent);
  }
  .named {
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0;
    padding-top: 0;
    overflow: hidden;
  }
  .named > :global(button) {
    padding: 0;
    overflow: hidden;
    border: 0;
    background: none;
    font-weight: bold;
    text-overflow: ellipsis;
    white-space: nowrap;
    /* Whoever comes to the name with the arrows sees the knobs under it too. */
    scroll-margin-bottom: 6em;
  }
  /* All of the card can be touched, and not only its name. */
  .named > :global(button)::after {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: 10px;
  }
  .named > :global(button:focus-visible) {
    outline: none;
  }
  .named > :global(button:focus-visible)::after {
    outline: 3px solid #fff;
    outline-offset: -3px;
  }
  .knobs {
    display: grid;
    grid-template-columns: var(--knobs, repeat(auto-fit, minmax(4.6em, 1fr)));
    align-content: center;
    gap: 0.3em;
  }
  .knob {
    display: grid;
    justify-items: center;
    padding: 0.2em 0;
    border-radius: 8px;
    white-space: nowrap;
  }
  .knob > div {
    position: relative;
    z-index: 1;
    width: 48px;
    height: 48px;
  }
  .held {
    background: #3a3544;
  }
  /* A long name goes on below, beside its neighbors and not over them. */
  span {
    text-align: center;
    white-space: normal;
  }
  b {
    color: var(--accent);
  }
</style>
