<script lang="ts">
  import { COMMANDS } from './commands';
  import GuideStep from './GuideStep.svelte';
  import { DECK_GUIDES, type Guide, GUIDES } from './help';
  import { keyName, SHORTCUTS } from './keyboard';
  import type { Session } from './session.svelte';

  type Props = { session: Session; isDeck?: boolean };
  const { session, isDeck = false }: Props = $props();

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
    session.commands.back();
  };
</script>

<div class={{ whole: !isDeck }}>
  <nav aria-label="Help">
    {#each pages as title, at (title)}
      <button
        type="button"
        class={{ on: page === at }}
        aria-current={page === at ? 'page' : undefined}
        onclick={() => {
          page = at;
        }}>{title}</button
      >
    {/each}
  </nav>
  <article>
    <header>
      <h1>{pages[page]}</h1>
      {#if guide && !guide.isReading && !isDeck}
        <button
          type="button"
          class="on"
          onclick={() => {
            show(guide);
          }}>Show me on the deck</button
        >
      {/if}
      {#if !isDeck}<button type="button" onclick={session.commands.back}>Back to the deck</button
        >{/if}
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
  nav button {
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
