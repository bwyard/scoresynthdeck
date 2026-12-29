<script lang="ts">
  type Props = {
    label: string;
    /** Its place and size. */
    style: string;
    /** One step on, or back. */
    onturn: (way: 'up' | 'down') => void;
    onpress: () => void;
    onletgo: () => void;
    /** It was turned, or the finger went away, so it is no press. */
    onforget: () => void;
    /** For a key and for a screen reader. */
    onclick: () => void;
  };
  /** A knob without an end, that can be pressed too. */
  const { label, style, onturn, onpress, onletgo, onforget, onclick }: Props = $props();

  /** How far a finger moves for one step. */
  const STEP = 14;
  /** One notch of a mouse wheel is more than this. A touchpad tells of a few pixels at a time. */
  const ROLL = 40;
  const DEGREES = 20;
  let from = $state.raw<number | null>(null);
  let isTurned = $state(false);
  let angle = $state(0);
  let rolled = 0;

  const turn = (way: 1 | -1) => {
    angle += way * DEGREES;
    onturn(way > 0 ? 'down' : 'up');
  };
  const roll = (by: number) => {
    rolled = Math.sign(by) === Math.sign(rolled) ? rolled + by : by;
    if (Math.abs(rolled) < ROLL) return;
    turn(rolled > 0 ? 1 : -1);
    rolled = 0;
  };
  const forget = () => {
    from = null;
    onforget();
  };
</script>

<button
  type="button"
  aria-label={label}
  title="Turn it for up and down, press it for OK"
  {style}
  style:--turn="{angle}deg"
  onmousedown={(event) => {
    // The place on the screen stays chosen.
    event.preventDefault();
  }}
  onpointerdown={(event) => {
    if (event.button !== 0) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    from = event.clientY;
    isTurned = false;
    onpress();
  }}
  onpointermove={({ clientY }) => {
    if (from === null || Math.abs(clientY - from) < STEP) return;
    if (!isTurned) onforget();
    isTurned = true;
    const way = clientY > from ? 1 : -1;
    from += way * STEP;
    turn(way);
  }}
  onpointerup={() => {
    if (from !== null && !isTurned) onletgo();
    from = null;
  }}
  onpointercancel={forget}
  oncontextmenu={(event) => {
    // A finger that stays would open it.
    event.preventDefault();
  }}
  onwheel={(event) => {
    event.preventDefault();
    // Some mice tell of lines, not pixels.
    roll(event.deltaMode === 0 ? event.deltaY : event.deltaY * ROLL);
  }}
  onclick={({ detail }) => {
    // A finger or the mouse was heard above.
    if (detail === 0) onclick();
  }}
></button>

<style>
  button {
    box-sizing: border-box;
    padding: 0;
    border: 2px solid #121015;
    border-radius: 50%;
    background: radial-gradient(circle at 50% 50%, var(--accent) 42%, #45414d 45%, #35313c 68%);
    box-shadow: 2px 4px 7px #0007;
    cursor: ns-resize;
    touch-action: none;
  }
  button:active {
    filter: brightness(1.2);
  }
  button::after {
    content: '';
    position: absolute;
    left: 47%;
    top: 4%;
    width: 6%;
    height: 14%;
    border-radius: 2px;
    background: #fff;
    transform-origin: 50% 329%;
    transform: rotate(var(--turn));
  }
</style>
