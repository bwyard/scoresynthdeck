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

<div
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

<style>
  /* As large as its place. */
  div {
    position: relative;
    box-sizing: border-box;
    width: 100%;
    height: 100%;
    border-radius: 50%;
    border: 2px solid #121015;
    background: radial-gradient(circle at 50% 40%, #45414d 62%, #24212b 66%);
    box-shadow: 2px 4px 7px #0007;
    cursor: ns-resize;
    touch-action: none;
  }
  div::after {
    content: '';
    position: absolute;
    left: 47%;
    top: 8%;
    width: 6%;
    height: 33%;
    border-radius: 2px;
    background: #fff;
    transform-origin: 50% 127%;
    transform: rotate(var(--turn));
  }
</style>
