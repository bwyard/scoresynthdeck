<script lang="ts">
  import { barOf, isBeat, lengthText, loudnessText, type Row, rowText } from '../listing';
  import { noteName } from '../notes';
  import { STEPS } from '../song';
  import { comeIntoView } from '../steer';

  type Props = {
    row: Row;
    isChosen: boolean;
    /** Whether it plays now, and whether the list goes along with that. */
    isNow: boolean;
    isFollowed: boolean;
    onchoose: () => void;
    onok: () => void;
  };
  const { row, isChosen, isNow, isFollowed, onchoose, onok }: Props = $props();
  const { step, nth, played } = $derived(row);

  /** When a knob goes to another line, the arrows go on from there. */
  const bring = (line: HTMLElement) => {
    comeIntoView(line);
    if (line.parentElement?.contains(document.activeElement)) line.focus({ preventScroll: true });
  };
</script>

<!-- A line is too thin to be sure of, so a finger only chooses it. OK, which has no place, does more. -->
<button
  type="button"
  class={[
    'row',
    { beat: isBeat(step), bar: step % STEPS === 0 && nth === 0, now: isNow, on: isChosen },
  ]}
  data-chosen={isChosen ? '' : undefined}
  aria-pressed={isChosen}
  aria-label={rowText(row)}
  onfocus={onchoose}
  onclick={(event) => {
    if (event.detail > 0) onchoose();
    else onok();
  }}
  {@attach isChosen && bring}
  {@attach isFollowed && comeIntoView}
>
  <span>{step % STEPS === 0 && nth === 0 ? `Bar ${String(barOf(step))}` : ''}</span>
  <span class="number">{nth === 0 ? (step % STEPS) + 1 : ''}</span>
  {#if played}
    <b>{noteName(played.note)}</b>
    <span class="number">{played.loudness === undefined ? '' : loudnessText(played.loudness)}</span>
    <span class="number">{played.length === undefined ? '' : lengthText(played.length)}</span>
    <small>{[played.late, played.sound].filter(Boolean).join(', ')}</small>
  {/if}
</button>

<style>
  .row {
    display: grid;
    /* Not in rem: on the deck the browser of Linux does not make those larger with the rest. */
    grid-template-columns: 2.9em 1.4em 2.6em 2em 2.4em minmax(0, 1fr);
    align-items: center;
    gap: 0.5em;
    height: 1.35em;
    min-height: 0;
    padding: 0 0.4em;
    font-size: 1rem;
    line-height: 1.2;
    white-space: nowrap;
    text-align: left;
    background: #26232c;
    border: 0;
    border-radius: 4px;
  }
  .beat {
    background: #46414f;
  }
  .bar {
    border-top: 2px solid var(--accent);
  }
  .on {
    color: var(--on-accent);
    background: var(--accent);
  }
  .now {
    box-shadow: inset 0 0 0 2px #fff;
  }
  .number {
    text-align: right;
  }
  small {
    overflow: hidden;
    font-size: 0.8rem;
    text-overflow: ellipsis;
  }
</style>
