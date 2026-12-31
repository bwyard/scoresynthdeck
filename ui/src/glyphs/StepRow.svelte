<script lang="ts">
  import { barOf, isBeat, type Listed, type Row, stepInBarOf } from '../listing';
  import { lengthText, loudnessText, rowText } from '../listing-text';
  import { chanceText } from '../chance';
  import { noteName } from '../notes';
  import { comeIntoView } from '../steer';

  type Props = {
    row: Row;
    /** Large enough for a finger, with less at its end. */
    isLarge?: boolean;
    isChosen: boolean;
    /** Whether it is one of the lines that are changed together. */
    isPicked: boolean;
    /** Whether it plays now, and whether the list goes along with that. */
    isNow: boolean;
    isFollowed: boolean;
    onchoose: () => void;
    onok: () => void;
  };
  const {
    row,
    isLarge = false,
    isChosen,
    isPicked,
    isNow,
    isFollowed,
    onchoose,
    onok,
  }: Props = $props();
  const { nth, played } = $derived(row);
  const isFirst = $derived(stepInBarOf(row) === 1 && nth === 0);

  const chanceOf = ({ chance }: Listed) => (chance === undefined ? '' : chanceText(chance));
  const rest = (played: Listed) =>
    [chanceOf(played), played.late, played.sound].filter(Boolean).join(', ');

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
    { beat: isBeat(row), bar: isFirst, now: isNow, picked: isPicked, on: isChosen, large: isLarge },
  ]}
  data-chosen={isChosen ? '' : undefined}
  aria-pressed={isChosen}
  aria-label="{rowText(row)}{isPicked ? ', picked' : ''}"
  onfocus={onchoose}
  onclick={(event) => {
    if (event.detail > 0) onchoose();
    else onok();
  }}
  {@attach isChosen && bring}
  {@attach isFollowed && comeIntoView}
>
  <span>{isFirst ? `Bar ${String(barOf(row))}` : ''}</span>
  <span class="number">{nth === 0 ? stepInBarOf(row) : ''}</span>
  {#if played}
    <b>{noteName(played.note)}</b>
    <span class="number">{played.loudness === undefined ? '' : loudnessText(played.loudness)}</span>
    <span class="number">{played.length === undefined ? '' : lengthText(played.length)}</span>
    <small>{isLarge ? chanceOf(played) : rest(played)}</small>
  {/if}
</button>

<style>
  .row {
    display: grid;
    /* The list has them, so that its headings are right above. */
    grid-template-columns: var(--places);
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
  .large {
    height: auto;
    min-height: 44px;
  }
  .large b {
    font-size: 1.25em;
  }
  .beat {
    background: #46414f;
  }
  .bar {
    border-top: 2px solid var(--accent);
  }
  .picked {
    box-shadow: inset 0.35em 0 0 var(--accent);
    background: #6b4a35;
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
