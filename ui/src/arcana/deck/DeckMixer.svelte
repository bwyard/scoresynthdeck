<script lang="ts">
  import NotReady from '../../glyphs/NotReady.svelte';
  import Turner from '../../glyphs/Turner.svelte';
  import Where from '../../glyphs/Where.svelte';
  import type { Session } from '../../session.svelte';
  import Button from '../../sparks/Button.svelte';
  import RangeBox from '../../sparks/RangeBox.svelte';
  import Scroll from '../../sparks/Scroll.svelte';
  import { DIALS } from '../../strip';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { mixer, mixing } = $derived(session);
  const next = $derived.by(() => {
    if (mixing.faded) return `${mixing.faded}. Press Groups`;
    return mixer.isWhole ? 'For everything that is heard' : 'The knobs turn the chosen sound';
  });
</script>

{#snippet range(name: string, value: number, text: string, onchange: (value: number) => unknown)}
  <RangeBox
    label={name}
    value={Math.round(value * 100)}
    least={0}
    most={100}
    {text}
    onchange={(next) => {
      onchange(next / 100);
    }}
  />
{/snippet}

<div class={['page', { whole: mixer.isWhole }]}>
  <Where news={session.news} path={['Mixer', mixer.isWhole ? 'Whole song' : undefined]} {next}>
    {#if session.shows('Same in all parts')}
      <Button size="tight" disabled={!mixer.canBeEverywhere} onclick={mixer.everywhere}
        >Same in all parts</Button
      >
    {/if}
    <Button size="tight" onclick={() => session.show('groups')}>Groups</Button>
    <Button
      size="tight"
      isOn={mixer.isWhole}
      aria-pressed={mixer.isWhole}
      onclick={mixer.toggleWhole}>Whole song</Button
    >
  </Where>
  {#if mixer.isWhole}
    <Scroll name="Whole song">
      <div class="room" role="group" aria-label="Make room for the kick">
        <span>Make room for the kick</span>
        <Turner
          name="Kick"
          text={mixer.room.kick}
          less="Pad before"
          more="Pad after"
          onturn={mixer.kickBy}
        />
        <Button
          size="tight"
          aria-pressed={mixer.room.isOn}
          isOn={mixer.room.isOn}
          onclick={mixer.toggleRoom}>{mixer.room.isOn ? 'On' : 'Off'}</Button
        >
      </div>
      {#each mixer.whole as { name, value, text, knob } (name)}
        <div class="line" role="group" aria-label={name}>
          <span>{name}</span>
          {@render range(name, value, text, (next) => mixer.slideWhole(knob, next))}
          <b>{text}</b>
        </div>
      {/each}
    </Scroll>
  {:else}
    <div class="dials" role="group" aria-label="What the sliders show">
      {#each DIALS as { dial, name } (dial)}
        <Button
          size="tight"
          isOn={dial === mixer.shown}
          aria-pressed={dial === mixer.shown}
          onclick={() => {
            mixer.show(dial);
          }}>{name}</Button
        >
      {/each}
    </div>
    <Scroll name="Sounds">
      {#each mixer.lines as line, at (at)}
        <div class="line sound" role="group" aria-label={line.name}>
          <Button
            isLeft
            size="tight"
            isOn={line.isChosen}
            aria-pressed={line.isChosen}
            onclick={() => {
              mixer.choose(line.which);
            }}><span class={['name', { off: line.isOff }]}>{line.name}</span></Button
          >
          {@render range(line.name, line.value, line.text, (next) => mixer.slide(line, next))}
          <b>{line.text}</b>
          <Button
            size="tight"
            aria-label="{line.name} is {line.isOff ? 'off' : 'on'}"
            aria-pressed={!line.isOff}
            onclick={() => mixer.toggle(line)}>{line.isOff ? 'Off' : 'On'}</Button
          >
          <Button
            size="tight"
            isOn={line.isAlone}
            aria-label="Only {line.name}"
            aria-pressed={line.isAlone}
            onclick={() => {
              mixer.toggleSolo(line);
            }}>Solo</Button
          >
        </div>
      {/each}
      <NotReady name="Microphone" />
    </Scroll>
  {/if}
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    gap: 0.4em;
    min-height: 0;
  }
  .whole {
    grid-template-rows: auto minmax(0, 1fr);
  }
  .dials {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 0.3em;
  }
  .line {
    display: grid;
    grid-template-columns: 11em minmax(0, 1fr) 4.4em;
    align-items: center;
    gap: 0.6em;
  }
  .sound {
    grid-template-columns: 11em minmax(0, 1fr) 5.6em 3.2em 3.6em;
    gap: 0.4em;
  }
  .room {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) 4.4em;
    align-items: center;
    gap: 0.6em;
  }
  span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* A long name takes two lines. */
  .name {
    display: block;
    line-height: 1.05;
    /* Or the tail of a g is cut off. */
    padding-block: 0.15em;
    white-space: normal;
  }
  .off {
    text-decoration: line-through;
  }
  b {
    color: var(--accent);
    text-align: right;
    white-space: nowrap;
  }
</style>
