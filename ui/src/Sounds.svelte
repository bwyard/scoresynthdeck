<script lang="ts">
  import { untrack } from 'svelte';
  import { partName, PIANO } from './parts';
  import { homeOf } from './ready';
  import type { Session } from './session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const OWN = 'Make your own';

  const target = $derived(session.selected === PIANO ? 'the piano' : partName(session.selected));
  const names = $derived([...session.groups.map(({ name }) => name), OWN]);
  const homeFor = (part: number) =>
    untrack(() => {
      const home = homeOf(session.groups, session.parts[part]);
      return home < 0 ? session.groups.length : home;
    });
  /** Another pad begins at its own group. After that it stays where somebody looks. */
  let open = $derived(homeFor(session.selected));
  const group = $derived(session.groups[open]);

  type Choice = { name: string; isOn: boolean; pick: () => void };
  const choices = $derived<readonly Choice[]>(
    group
      ? group.presets.map((preset) => ({
          name: preset.name,
          isOn: session.ready === preset,
          pick: () => {
            session.chooseReady(preset);
          },
        }))
      : session.sounds.map(({ name }, at) => ({
          name,
          isOn: session.part?.sound === at,
          pick: () => {
            session.choose(at);
          },
        })),
  );
</script>

<div class="picker">
  <h2>Pick a sound for {target}</h2>
  <nav aria-label="Groups of sounds">
    {#each names as name, at (name)}
      <button
        class={{ on: open === at }}
        aria-current={open === at ? 'true' : undefined}
        onclick={() => {
          open = at;
        }}>{name}</button
      >
    {/each}
  </nav>
  <div class={{ sounds: true, many: !group }}>
    {#each choices as { name, isOn, pick } (name)}
      <button class={{ on: isOn }} aria-pressed={isOn} onclick={pick}>{name}</button>
    {/each}
  </div>
</div>

<style>
  .picker {
    display: grid;
    grid-template-columns: 116px minmax(0, 1fr);
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.35rem 0.7rem;
    min-height: 0;
  }
  h2 {
    grid-column: 1 / -1;
  }
  nav,
  .sounds {
    display: grid;
    gap: 0.3rem;
    min-height: 0;
  }
  nav {
    grid-auto-rows: minmax(0, 1fr);
  }
  .sounds {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-template-rows: repeat(8, minmax(0, 1fr));
  }
  .many {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  :global(.device) .picker {
    grid-template-columns: 250px minmax(0, 1fr);
  }
  /* Large enough for a finger. */
  :global(.device) nav {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  :global(.device) .sounds {
    grid-template-columns: repeat(3, minmax(0, 1fr));
    grid-template-rows: repeat(6, minmax(0, 1fr));
  }
  :global(.device) .many {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
  button {
    padding: 0 0.2rem;
    font-size: 0.78rem;
    line-height: 1.05;
  }
  nav button {
    padding: 0 0.5rem;
    text-align: left;
  }
</style>
