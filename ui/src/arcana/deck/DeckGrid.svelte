<script lang="ts">
  import { whereText } from '../../arranging';
  import SoundHead from '../../glyphs/SoundHead.svelte';
  import StepButton from '../../glyphs/StepButton.svelte';
  import { BEAT } from '../../lengths';
  import type { Session } from '../../session.svelte';
  import Button from '../../sparks/Button.svelte';
  import Scroll from '../../sparks/Scroll.svelte';
  import { tellScrolled } from '../../scrolled';
  import { comeIntoView } from '../../steer';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { arranging, grid, more, tape } = $derived(session);
  const line = $derived(grid.lines[grid.at]);
  const MOST_BARS = 4;
  const first = $derived(grid.bar - (grid.bar % MOST_BARS));
  const bars = $derived(
    Array.from({ length: Math.min(grid.bars - first, MOST_BARS) }, (_, at) => first + at),
  );
  const hint = $derived.by(() => {
    if (line && grid.hasSound) return 'Touch here for another sound';
    return line && line.closed === undefined ? 'This row has more than one sound' : '';
  });
</script>

<div class="page">
  <SoundHead
    news={session.news}
    name={line?.name ?? 'No sound'}
    {hint}
    before={{
      isOff: grid.at === 0,
      go: () => {
        grid.chooseNext(-1);
      },
    }}
    after={{
      isOff: grid.at >= grid.lines.length - 1,
      go: () => {
        grid.chooseNext(1);
      },
    }}
    onopen={line && grid.hasSound ? grid.openSound : undefined}
  />
  <div class="line" role="group" aria-label="Where you are">
    <Button onclick={session.commands.build}>◀ All parts</Button>
    <h2>Part <b>{arranging.at + 1} {whereText(tape.song)}</b></h2>
    {#if grid.bars > 1}
      <span class="bars" role="group" aria-label="Which bar">
        Bar
        {#if grid.bars > MOST_BARS}
          <Button
            aria-label="Bars before"
            disabled={first === 0}
            onclick={() => {
              grid.goToBar(first - MOST_BARS);
            }}>◀</Button
          >
        {/if}
        {#each bars as bar (bar)}
          <Button
            isOn={bar === grid.bar}
            aria-label="Bar {bar + 1}"
            aria-pressed={bar === grid.bar}
            onclick={() => {
              grid.goToBar(bar);
            }}>{bar + 1}</Button
          >
        {/each}
        {#if grid.bars > MOST_BARS}
          <Button
            aria-label="More bars"
            disabled={first + MOST_BARS >= grid.bars}
            onclick={() => {
              grid.goToBar(first + MOST_BARS);
            }}>▶</Button
          >
        {/if}
      </span>
    {/if}
    <Button isOn={tape.playing} onclick={grid.togglePlay}>{tape.playing ? 'Stop' : 'Play'}</Button>
    <Button
      aria-expanded={more.box === 'more'}
      onclick={() => {
        more.open();
      }}>More</Button
    >
    <Button onclick={grid.startAdding}>Add</Button>
  </div>
  {#if grid.lines.length === 0}
    <p class="empty">Nothing is in this part yet. Touch Add and pick a sound.</p>
  {:else}
    <div class="rows" {@attach tellScrolled}>
      <Scroll name="Sounds in this part">
        {#each grid.lines as { of, name, about, closed, cells }, at (at)}
          {const isChosen = $derived(at === grid.at)}
          <div
            class="row"
            role="group"
            aria-label={name}
            onfocusin={() => {
              grid.choose(of);
            }}
            {@attach isChosen && comeIntoView}
          >
            <Button
              isLeft
              hasMark={isChosen}
              aria-pressed={isChosen}
              onclick={() => {
                grid.choose(of);
              }}
              ><span>{name}</span>{#if about && !closed}<small>{about}</small>{/if}</Button
            >
            {#if closed}
              <p>{closed} {about}</p>
            {:else}
              {#each cells as { step, at: from, text, after, isLate, ...cell } (step)}
                <StepButton
                  {...cell}
                  label="Step {step + 1} of {name}{text}"
                  isStrong={from % BEAT === 0}
                  isNow={grid.isNow(step)}
                  onpress={grid.hold}
                  onclick={() => void grid.toggle(of, from)}
                  >{#if after || isLate}<small class="more"
                      >{after ? `+${String(after)}` : 'late'}</small
                    >{/if}</StepButton
                >
              {/each}
            {/if}
          </div>
        {/each}
      </Scroll>
    </div>
  {/if}
</div>

<style>
  .page {
    --colour: var(--accent);
    --step: #322e39;
    --strong: #443f4e;
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    gap: var(--gap);
    min-height: 0;
  }
  .line,
  .bars {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    white-space: nowrap;
  }
  .line > :global(button) {
    flex: none;
  }
  .bars > :global(button) {
    min-width: 44px;
  }
  h2 {
    flex: 1;
    min-width: 0;
    margin: 0;
    overflow: hidden;
    font-size: 1rem;
    font-weight: normal;
    text-overflow: ellipsis;
  }
  .rows {
    position: relative;
    display: grid;
    min-height: 0;
  }
  .rows > :global([data-scrolls]) {
    grid-auto-rows: minmax(44px, 4.5em);
    gap: 0.25em;
    max-height: 100%;
    /* On Linux a real bar takes the clicks on the last step. */
    scrollbar-width: none;
  }
  @media (pointer: fine) {
    .rows::after {
      content: '';
      position: absolute;
      top: var(--from);
      right: -0.6rem;
      width: 4px;
      height: var(--seen);
      background: #6a6375;
      border-radius: 2px;
    }
  }
  .row {
    display: grid;
    grid-template-columns: 8.4em repeat(16, minmax(0, 1fr));
    gap: 0.25em;
  }
  .row span,
  .row small {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .row span {
    line-height: 1.1;
  }
  .row span:has(+ small) {
    font-size: 0.82rem;
    line-height: 1;
  }
  .row > :global(button) {
    gap: 0;
    padding-block: 0;
  }
  .row .more {
    font-size: 0.75rem;
    line-height: 1.1;
    opacity: 1;
  }
  .row small {
    font-size: 0.8rem;
    line-height: 1.1;
    white-space: nowrap;
    opacity: 0.8;
  }
  .row p {
    grid-column: 2 / -1;
    align-self: center;
    padding-left: 0.5em;
  }
  p {
    margin: 0;
  }
  .empty {
    align-self: center;
    text-align: center;
  }
</style>
