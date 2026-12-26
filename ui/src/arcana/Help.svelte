<script lang="ts">
  import { COMMANDS } from '../commands';
  import GuideStep from '../glyphs/GuideStep.svelte';
  import { DECK_GUIDES, type Guide, GUIDES } from '../help';
  import { keyName, SHORTCUTS } from '../keyboard';
  import type { Session } from '../session.svelte';

  import Button from '../sparks/Button.svelte';

  type Props = {
    session: Session;
    /** Goes back from the page. On the screen of the deck there is nothing to go back to. */ onback?: () => void;
  };
  const { session, onback }: Props = $props();
  const isDeck = $derived(!onback);

  const guides = $derived(isDeck ? DECK_GUIDES : GUIDES);
  const pages = $derived([
    ...guides.map(({ title }) => title),
    'The 24 synths',
    ...(isDeck ? [] : ['Keys on your keyboard']),
  ]);
  let page = $state(0);
  const guide = $derived(guides[page]);
  const isSounds = $derived(page === guides.length);

  const show = (shown: Guide) => {
    session.coach.start(shown);
    onback?.();
  };
</script>

<div class={{ whole: !isDeck }}>
  <nav aria-label="Help">
    {#each pages as title, at (title)}
      <Button
        isOn={page === at}
        aria-current={page === at ? 'page' : undefined}
        onclick={() => {
          page = at;
        }}>{title}</Button
      >
    {/each}
  </nav>
  <article>
    <header>
      <h1>{pages[page]}</h1>
      {#if guide && !guide.isReading && !isDeck}
        <Button
          isOn
          onclick={() => {
            show(guide);
          }}>Show me on the deck</Button
        >
      {/if}
      {#if onback}<Button onclick={onback}>Back to the deck</Button>{/if}
    </header>
    {#if guide}
      <ol>
        {#each guide.steps as step (step)}<li><GuideStep {step} /></li>{/each}
      </ol>
    {:else if isSounds}
      <dl>
        {#each session.sounds as { name, about, dials } (name)}
          <dt>{name}</dt>
          <dd>
            {about}
            <small>{dials.map((dial) => dial.name).join(' · ')}</small>
          </dd>
        {/each}
      </dl>
    {:else}
      <dl>
        <dt>A to ; and the row above</dt>
        <dd>The piano</dd>
        <dt>1 to 8</dt>
        <dd>The first eight pads</dd>
        {#each Object.entries(SHORTCUTS) as [code, command] (code)}
          <dt>{keyName(code)}</dt>
          <dd>{COMMANDS[command]}</dd>
        {/each}
      </dl>
    {/if}
  </article>
</div>

<style>
  div {
    display: grid;
    grid-template-columns: 15rem minmax(0, 1fr);
    gap: 1.2rem;
    min-height: 0;
  }
  .whole {
    box-sizing: border-box;
    height: 100vh;
    padding: 1rem;
  }
  nav,
  article {
    overflow-y: auto;
  }
  nav {
    display: grid;
    align-content: start;
    gap: 0.35rem;
    padding: 3px;
  }
  nav > :global(button) {
    padding: 0.4rem 0.7rem;
    text-align: left;
  }
  header {
    display: flex;
    align-items: center;
    gap: 0.6rem;
  }
  h1 {
    flex: 1;
    margin: 0;
    font-size: 1.3rem;
  }
  ol {
    max-width: 42rem;
    padding-left: 1.5rem;
  }
  li {
    margin-bottom: 0.8rem;
    line-height: 1.5;
  }
  dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 0.5rem 1.2rem;
  }
  dt {
    font-weight: 600;
  }
  dd {
    margin: 0;
  }
  small {
    display: block;
    color: #cfc8da;
  }
</style>
