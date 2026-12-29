<script lang="ts">
  import Reading from '../glyphs/Reading.svelte';
  import { RELEASES } from '../releases';
  import type { Session } from '../session.svelte';
  import SettingsHead from './SettingsHead.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

<div class="page">
  <SettingsHead {session} page="news" next="What each version brought" />
  <Reading
    label="Versions"
    pages={RELEASES.map(({ version }) => ({ title: `Version ${version}` }))}
  >
    {#snippet text(at: number)}
      {#each RELEASES.slice(at, at + 1) as release (release.version)}
        <p>{release.date}</p>
        {#each release.parts as { name, items } (name)}
          <h3>{name}</h3>
          <ul>
            {#each items as item (item)}<li>{item}</li>{/each}
          </ul>
        {/each}
      {/each}
    {/snippet}
  </Reading>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.4rem;
    min-height: 0;
  }
  p {
    margin: 0;
    opacity: 0.8;
  }
  h3 {
    margin: 0.4rem 0 0;
    font-size: 1rem;
    color: var(--accent);
  }
  ul {
    margin: 0.2rem 0 0;
    /* Not in rem, which the browser of Linux does not make larger here. */
    padding-left: 1.2em;
  }
  li {
    margin-bottom: 0.3rem;
    line-height: 1.35;
  }
</style>
