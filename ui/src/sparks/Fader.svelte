<script lang="ts">
  type Props = {
    label: string;
    /** From 0 to 1. */
    value: number;
    /** Where it is, in words. */
    text?: string | undefined;
    /** Up is more. Otherwise it goes from left to right. */
    isUp: boolean;
    /** Its place, and how large its cap is. */
    style: string;
    onchange: (value: number) => void;
  };
  const { label, value, text, isUp, style, onchange }: Props = $props();

  const STEPS = 100;
  /** With these a slider is moved, so they do nothing else in the window then. */
  const MOVES = /^(Arrow|Page|Home|End)/;
</script>

<input
  type="range"
  class={{ up: isUp }}
  {style}
  aria-label={label}
  aria-valuetext={text}
  aria-orientation={isUp ? 'vertical' : 'horizontal'}
  min={0}
  max={STEPS}
  value={Math.round(value * STEPS)}
  onkeydown={(event) => {
    if (MOVES.test(event.key)) event.stopPropagation();
  }}
  oninput={(event) => {
    onchange(event.currentTarget.valueAsNumber / STEPS);
  }}
/>

<style>
  input {
    margin: 0;
    background: none;
    cursor: grab;
    touch-action: none;
    appearance: none;
    --fall: 1px 2px;
  }
  input:active {
    cursor: grabbing;
  }
  /* The browser of Linux does not draw a slider with vertical writing upright. */
  .up {
    transform: rotate(-90deg);
    --fall: -2px 1px;
  }
  input::-webkit-slider-runnable-track {
    height: 100%;
    background: none;
  }
  /* A cap with a hollow for the finger, and a line in its middle. */
  input::-webkit-slider-thumb {
    width: var(--long);
    height: var(--wide);
    border: 1px solid #8d887d;
    border-radius: 3px;
    background: linear-gradient(
      90deg,
      #fff,
      var(--paint-cap) 22%,
      #dcd7cb 43%,
      var(--paint-capLine) 43% 57%,
      #dcd7cb 57%,
      var(--paint-cap) 78%,
      #c9c4b8
    );
    box-shadow: var(--fall) 4px #0009;
    appearance: none;
  }
  input:hover::-webkit-slider-thumb {
    border-color: var(--paint-words);
  }
</style>
