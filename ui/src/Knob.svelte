<script lang="ts">
  type Props = { label: string; value: number; onchange: (value: number) => void };
  const { label, value, onchange }: Props = $props();

  const TRAVEL = 160;
  const STEPS: Readonly<Record<string, number>> = {
    ArrowUp: 0.05,
    ArrowRight: 0.05,
    ArrowDown: -0.05,
    ArrowLeft: -0.05,
  };
  let from = $state.raw<{ y: number; value: number } | null>(null);

  const set = (next: number) => onchange(Math.min(1, Math.max(0, next)));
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
    style:--turn="{value * 270 - 135}deg"
    onpointerdown={(event) => {
      event.currentTarget.setPointerCapture(event.pointerId);
      from = { y: event.clientY, value };
    }}
    onpointermove={(event) => from && set(from.value + (from.y - event.clientY) / TRAVEL)}
    onpointerup={() => (from = null)}
    onpointercancel={() => (from = null)}
    onwheel={(event) => {
      event.preventDefault();
      set(value - Math.sign(event.deltaY) * 0.03);
    }}
    onkeydown={(event) => {
      const step = STEPS[event.key];
      if (step === undefined) return;
      event.preventDefault();
      event.stopPropagation();
      set(value + step);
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
  .dial:focus-visible {
    outline: 3px solid #fff;
    outline-offset: 2px;
  }
</style>
