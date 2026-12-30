<script lang="ts">
  import { inRange } from '../notes';
  import { percent } from '../placing';
  import { placeIn } from '../pointing';

  export type Mark = {
    /** From 0 to 1 of what is seen. */
    readonly at: number;
    readonly name: string;
    readonly isChosen?: boolean;
  };
  type Props = {
    label: string;
    outline: readonly (readonly [low: number, high: number])[];
    marks?: readonly Mark[];
    /** What is played, from 0 to 1 of what is seen. The rest is darker. */
    range?: readonly [from: number, to: number] | undefined;
    /** A finger came down, moved or left. */
    ondown?: (right: number) => void;
    onmove?: (right: number) => void;
    onlift?: () => void;
  };
  const { label, outline, marks = [], range, ondown, onmove, onlift }: Props = $props();
  type Pointer = PointerEvent & { currentTarget: HTMLElement };

  const MIDDLE = 50;
  const points = $derived.by(() => {
    const place = (at: number, x: number) =>
      `${String((at / Math.max(outline.length - 1, 1)) * 100)},${String(MIDDLE - x * 48)}`;
    const top = outline.map(([, high], at) => place(at, high));
    const bottom = outline.map(([low], at) => place(at, low)).toReversed();
    return [...top, ...bottom].join(' ');
  });
  const inside = (part: number) => percent(inRange(part, 0, 1));
  /** A name needs this much room before the next line. Without it only the chosen one has a name. */
  const ROOM = 0.045;
  const seen = $derived(
    marks
      .map((mark, at) => ({ ...mark, gap: (marks[at + 1]?.at ?? 1) - mark.at }))
      .filter(({ at }) => at >= 0 && at <= 1)
      .map((mark) => ({
        ...mark,
        isNamed: [mark.isChosen, mark.gap >= ROOM, marks.length < 3].some(Boolean),
      })),
  );

  let finger: number | undefined;
  const down = (event: Pointer) => {
    if (finger !== undefined || !ondown) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    finger = event.pointerId;
    ondown(placeIn(event).right);
  };
  const move = (event: Pointer) => {
    if (event.pointerId === finger) onmove?.(placeIn(event).right);
  };
  const lift = (event: Pointer) => {
    if (event.pointerId !== finger) return;
    finger = undefined;
    onlift?.();
  };
</script>

<button
  type="button"
  aria-label={label}
  disabled={!ondown}
  onpointerdown={down}
  onpointermove={move}
  onpointerup={lift}
  onpointercancel={lift}
  onlostpointercapture={lift}
>
  <svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    <polygon {points} />
  </svg>
  {#if range}
    <span class="dark" style:left="0" style:width={inside(range[0])}></span>
    <span class="dark" style:left={inside(range[1])} style:right="0"></span>
  {/if}
  {#each seen as { at, name, isChosen, isNamed } (name)}
    <span class={['mark', { chosen: isChosen, last: at > 0.9 }]} style:left={inside(at)}
      >{#if isNamed}<b>{name}</b>{/if}</span
    >
  {/each}
</button>

<style>
  button {
    position: relative;
    overflow: hidden;
    width: 100%;
    height: 100%;
    padding: 0;
    background: linear-gradient(#17352a, #0b1512);
    touch-action: none;
    cursor: ew-resize;
  }
  button:disabled {
    opacity: 1;
    cursor: default;
  }
  button > * {
    position: absolute;
    top: 0;
    bottom: 0;
    pointer-events: none;
  }
  svg {
    inset: 0;
    width: 100%;
    height: 100%;
  }
  polygon {
    fill: #a5f0cd;
    stroke: #a5f0cd;
    stroke-width: 1;
    vector-effect: non-scaling-stroke;
  }
  .dark {
    background: #0b1512cc;
  }
  .mark {
    border-left: 3px solid #fff;
  }
  .mark b {
    position: absolute;
    top: 0;
    left: 0;
    padding: 0 0.3em;
    font-size: 1em;
    line-height: 1.3;
    color: #0b1512;
    background: #fff;
  }
  /* So the line is seen at the very end too. */
  .last {
    margin-left: -3px;
  }
  .last b {
    right: 0;
    left: auto;
  }
  .chosen {
    z-index: 1;
    border-color: var(--accent);
  }
  .chosen b {
    background: var(--accent);
  }
</style>
