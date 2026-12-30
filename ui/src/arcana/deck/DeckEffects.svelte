<script lang="ts">
  import Where from '../../glyphs/Where.svelte';
  import type { Session } from '../../session.svelte';
  import Button from '../../sparks/Button.svelte';
  import Knob from '../../sparks/Knob.svelte';
  import { comeIntoView } from '../../steer';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { chaining, more } = $derived(session);
  const { chosen, effects } = $derived(chaining);
  const isOfSound = $derived(chaining.what.kind === 'part');
  const owner = $derived(chaining.what.kind === 'song' ? 'the whole song' : chaining.soundName);

  const openReady = () => {
    chaining.listReady();
    more.open('list');
  };
  const openMore = () => {
    chaining.listMore();
    more.open('list');
  };
</script>

<div class="page">
  <Where
    news={session.news}
    path={[isOfSound ? 'Sounds' : 'Mixer', `Effects of ${owner}`]}
    next="The sound goes through them from left to right. {chaining.used} used"
  >
    {#if !isOfSound}
      <Button size="tight" onclick={() => session.show('mixer')}>Mixer</Button>
    {/if}
    <Button size="tight" onclick={openReady}>Ready-made ▾</Button>
  </Where>
  <div class="row" role="group" aria-label="Effects in their order">
    <span class="sound">{chaining.soundName}</span>
    {#each effects as effect (effect.id)}
      {const isChosen = $derived(effect === chosen)}
      <i aria-hidden="true">→</i>
      <Button
        isOn={isChosen}
        aria-pressed={isChosen}
        aria-label="{effect.name}, {effect.isOff ? 'off' : 'on'}"
        onclick={() => {
          chaining.choose(effect.id);
        }}
        {@attach isChosen && comeIntoView}
        ><b class={{ off: effect.isOff }}>{effect.name}</b><small
          >{effect.isOff ? 'Off' : 'On'}</small
        ></Button
      >
    {/each}
    <i aria-hidden="true">→</i>
    <Button onclick={openMore}>+ Add effect</Button>
  </div>
  {#if chosen}
    <section aria-label={chosen.name}>
      <div class="knobs" role="group" aria-label="Knobs of this effect">
        {#each chosen.knobs as { slider, step }, at (at)}
          <div class={['knob', { held: chaining.isInHand(at) }]}>
            <div>
              <Knob
                label={slider.name}
                value={slider.value}
                text={slider.text}
                places={slider.choices.length > 0 ? 1 / step : undefined}
                onchange={(value) => chaining.slide(at, value)}
              />
            </div>
            <span>{slider.name}</span>
            <b>{slider.text}</b>
          </div>
        {/each}
      </div>
      {#if chosen.choices.length > 0 || chosen.isInTime !== undefined}
        <div class="choices" role="group" aria-label="Kind">
          {#each chosen.choices as name, at (name)}
            <Button
              size="tight"
              isOn={at === chosen.choice}
              aria-pressed={at === chosen.choice}
              onclick={() => chaining.pickChoice(at)}>{name}</Button
            >
          {/each}
          {#if chosen.isInTime !== undefined}
            <Button
              size="tight"
              isOn={chosen.isInTime}
              aria-pressed={chosen.isInTime}
              onclick={chaining.toggleTime}>In time with the song</Button
            >
          {/if}
        </div>
      {/if}
    </section>
  {:else}
    <p>No effect yet. Add one, or pick a ready-made one.</p>
  {/if}
  <footer role="group" aria-label="The chosen effect">
    <Button size="tight" disabled={!chaining.canGoEarlier} onclick={chaining.earlier}
      >◀ Earlier</Button
    >
    <Button size="tight" disabled={!chaining.canGoLater} onclick={chaining.later}>Later ▶</Button>
    <Button size="tight" disabled={!chosen} onclick={chaining.toggle}
      >{chosen?.isOff ? 'Turn on' : 'Turn off'}</Button
    >
    <Button size="tight" disabled={!chosen} onclick={chaining.takeOut}>Take out</Button>
    {#if chaining.bankText}
      <Button size="tight" onclick={chaining.nextBank}>{chaining.bankText}</Button>
    {/if}
  </footer>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr) auto;
    grid-template-columns: minmax(0, 1fr);
    gap: 0.4em;
    min-height: 0;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 0.4em;
    margin: -4px;
    padding: 4px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .row > :global(button) {
    flex: 0 0 auto;
    display: grid;
    justify-items: start;
    min-width: 6.5em;
  }
  .row > :global(button:last-child) {
    align-self: stretch;
    align-content: center;
    background: none;
    border: 2px dashed #8d8698;
  }
  .sound {
    flex: 0 0 auto;
    max-width: 8em;
    font-weight: bold;
    line-height: 1.35;
  }
  i {
    font-style: normal;
  }
  .off {
    text-decoration: line-through;
  }
  small {
    font-size: 0.8rem;
  }
  section {
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto;
    gap: 0.4em;
    min-height: 0;
    padding: 0.4em 0.6em;
    overflow-y: auto;
    border: 2px solid var(--accent);
    border-radius: 12px;
    background: #2b2833;
  }
  .knobs {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(4.6em, 1fr));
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
    width: 48px;
    height: 48px;
  }
  /* The ones that the knobs under the screen turn. */
  .held {
    background: #3a3544;
  }
  .knob b {
    color: var(--accent);
  }
  .choices,
  footer {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(0, 1fr);
    gap: 0.4em;
  }
  .choices {
    grid-auto-columns: minmax(0, 13em);
  }
  p {
    margin: 0;
    align-self: center;
    text-align: center;
  }
</style>
