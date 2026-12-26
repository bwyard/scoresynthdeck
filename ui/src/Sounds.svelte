<script lang="ts">
  import { soundPath } from './paths';
  import { allOf, OWN, type Place } from './ready';
  import type { Session } from './session.svelte';
  import Where from './Where.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const names = $derived([...session.groups.map(({ name }) => name), OWN]);
  /** Follows the sound that is picked. In between, it stays where somebody looks. */
  const home = $derived(session.homeOf(session.selected));
  let open = $derived(session.homeOf(session.selected));
  const group = $derived(session.groups[open]);

  const choices = $derived.by(() => {
    const all = allOf(session.groups);
    const places: readonly (Place & { name: string })[] = group
      ? group.presets.map((preset) => ({
          list: 'ready',
          at: all.indexOf(preset),
          name: preset.name,
        }))
      : session.sounds.map(({ name }, at) => ({ list: 'own', at, name }));
    return places;
  });
  const isOn = ({ list, at }: Place) => session.place?.list === list && session.place.at === at;
</script>

<div class="picker">
  <Where {session} path={soundPath(session)} next="Pick a sound, or hit another pad" />
  <nav aria-label="Groups of sounds">
    {#each names as name, at (name)}
      <button
        type="button"
        class={{ on: open === at, home: home === at }}
        aria-current={open === at ? 'true' : undefined}
        onclick={() => {
          open = at;
        }}>{name}</button
      >
    {/each}
  </nav>
  <div class={{ sounds: true, many: !group }}>
    {#each choices as { name, ...place } (name)}
      <button
        type="button"
        class={{ on: isOn(place) }}
        aria-pressed={isOn(place)}
        onclick={() => {
          session.choose(place);
        }}>{name}</button
      >
    {/each}
  </div>
</div>

<style>
  .picker {
    display: grid;
    grid-template-columns: 5fr 9fr;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.35rem 0.7rem;
    min-height: 0;
  }
  /* Two columns, so that they are large enough for a finger. */
  nav,
  .sounds {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-template-rows: repeat(6, minmax(0, 1fr));
    gap: 0.3rem;
    min-height: 0;
  }
  .sounds {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  .many {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
  button {
    padding: 0 0.2rem;
    font-size: 0.78rem;
    line-height: 1.05;
  }
  nav button {
    padding: 0 0.4rem;
    text-align: left;
  }
  /* The same line as around the chosen pad: the sound that plays now is in here. */
  .home {
    box-shadow: inset 0 0 0 2px var(--accent);
  }
</style>
