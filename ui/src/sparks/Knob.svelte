<script lang="ts">
  import { inRange } from '../notes';

  type Props = {
    label: string;
    value: number;
    /** What it does and where it is, in words. */
    text?: string | undefined;
    /** How many things it goes through, one by one. Without them it turns freely. */
    places?: number | undefined;
    onchange: (value: number) => void;
  };
  const { label, value, text, places, onchange }: Props = $props();

  /** How far a finger moves for a whole turn. */
  const TRAVEL = 160;
  const WHEEL = 0.03;
  const ARROW = 0.05;
  const WAYS: Readonly<Record<string, number>> = {
    ArrowUp: 1,
    ArrowRight: 1,
    ArrowDown: -1,
    ArrowLeft: -1,
  };
  let from = $state.raw<{ y: number; value: number } | null>(null);

  const set = (next: number) => {
    onchange(inRange(next));
  };
  const step = (way: number, free: number) => {
    set(value + way * (places ? 1 / places : free));
  };
  const letGo = () => {
    from = null;
  };
</script>

<div class="knob">
  <div
    class="dial"
    role="slider"
    tabindex="0"
    aria-label={label}
    aria-valuemin={0}
    aria-valuemax={100}
    aria-valuenow={Math.round(value * 100)}
    aria-valuetext={text}
    style:--turn="{value * 270 - 135}deg"
    onpointerdown={(event) => {
      event.currentTarget.setPointerCapture(event.pointerId);
      from = { y: event.clientY, value };
    }}
    onpointermove={(event) => {
      if (from) set(from.value + (from.y - event.clientY) / TRAVEL);
    }}
    onpointerup={letGo}
    onpointercancel={letGo}
    onwheel={(event) => {
      event.preventDefault();
      step(-Math.sign(event.deltaY), WHEEL);
    }}
    onkeydown={(event) => {
      const way = WAYS[event.key];
      if (way === undefined) return;
      event.preventDefault();
      event.stopPropagation();
      step(way, ARROW);
    }}
  ></div>
  <span>{label}</span>
</div>

<style>
  .knob {
    display: grid;
    justify-items: center;
    gap: 0.4rem;
    font-size: 0.8rem;
  }
  .dial {
    position: relative;
    width: 56px;
    height: 56px;
    border-radius: 50%;
    border: 2px solid #121015;
    background: radial-gradient(circle at 35% 30%, #55505f, #26232c);
    box-shadow: 0 3px 6px #0008;
    cursor: ns-resize;
    touch-action: none;
  }
  .dial::after {
    content: '';
    position: absolute;
    left: calc(50% - 2px);
    top: 5px;
    width: 4px;
    height: 19px;
    border-radius: 2px;
    background: var(--accent);
    transform-origin: 50% 23px;
    transform: rotate(var(--turn));
  }
</style>
