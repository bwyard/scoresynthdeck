<script lang="ts">
  import SettingsHead from './SettingsHead.svelte';
  import { COLOURS, GROUNDS, SIZES } from '../looks.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { looks } = $derived(session);

  const colours = COLOURS.map(({ name, value }) => ({ name, colour: value }));
  const grounds = GROUNDS.map(({ name, value }) => ({ name, colour: value.button }));
  const sizes = SIZES.map(({ name }) => ({ name, colour: undefined }));
  /** The deck is already as large as fits, the real one and the drawn one. */
  const rows = $derived([
    { what: 'colour', name: 'Lights', choices: colours, chosen: looks.colour },
    { what: 'ground', name: 'Background', choices: grounds, chosen: looks.ground },
    ...(session.device || session.desk.page === 'deck'
      ? []
      : [{ what: 'size', name: 'Size', choices: sizes, chosen: looks.size } as const]),
  ] as const);
</script>

<div class="page">
  <SettingsHead {session} page="looks" next="You see it right away" />
  <section>
    {#each rows as { what, name, choices, chosen } (what)}
      <div class="row" role="group" aria-label={name}>
        <span>{name}</span>
        <div class="choices">
          {#each choices as choice (choice.name)}
            <Button
              size="tight"
              isOn={choice.name === chosen}
              aria-pressed={choice.name === chosen}
              onclick={() => {
                looks.choose(what, choice.name);
              }}
            >
              {#if choice.colour}<i style:background={choice.colour}></i>{/if}{choice.name}
            </Button>
          {/each}
        </div>
      </div>
    {/each}
  </section>
  <footer role="group" aria-label="Bottom bar">
    <Button onclick={looks.reset}>Back to how it was</Button>
  </footer>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    gap: 0.4rem;
    min-height: 0;
  }
  section {
    display: grid;
    align-content: safe space-evenly;
    gap: 0.3em;
    /* In the lowest window there is not room for all of them. */
    min-height: 0;
    overflow-y: auto;
  }
  .row {
    display: grid;
    /* Not in rem: on the deck the browser of Linux does not make those larger with the rest. */
    grid-template-columns: 7em minmax(0, 1fr);
    align-items: center;
    gap: 0.6rem;
  }
  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem;
  }
  .choices > :global(button) {
    flex: 1 1 auto;
    padding-inline: 0.3rem;
    white-space: nowrap;
  }
  i {
    display: inline-block;
    width: 0.8rem;
    height: 0.8rem;
    margin-right: 0.35rem;
    border: 1px solid #fff;
    border-radius: 50%;
    vertical-align: -0.05rem;
  }
  footer {
    display: flex;
    justify-content: end;
  }
</style>
