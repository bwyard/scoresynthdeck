<script lang="ts">
  import { type Button as PanelButton, BUTTONS } from '../buttons.svelte';
  import { ALL_COMMANDS, COMMANDS } from '../commands';
  import type { Session } from '../session.svelte';

  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { buttons } = $derived(session);

  let chosen = $state<PanelButton>('play');
  const job = $derived(buttons.jobOf(chosen));
</script>

<div>
  <h2>Pick a button, then what it does</h2>
  <section class="buttons" aria-label="Buttons">
    {#each BUTTONS as button, at (button)}
      <Button
        size="tight"
        isOn={chosen === button}
        aria-pressed={chosen === button}
        onclick={() => {
          chosen = button;
        }}
      >
        <small>Button {at + 1}</small>
        {COMMANDS[buttons.jobOf(button) ?? 'play']}
      </Button>
    {/each}
    <Button size="tight" onclick={buttons.reset}>Put all back</Button>
  </section>
  <section class="jobs" aria-label="What it does">
    {#each ALL_COMMANDS as command (command)}
      <Button
        size="tight"
        isOn={job === command}
        aria-pressed={job === command}
        onclick={() => {
          buttons.choose(chosen, command);
        }}
      >
        {COMMANDS[command]}
      </Button>
    {/each}
  </section>
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr);
    gap: 0.6rem;
  }
  section {
    display: grid;
    gap: 0.4rem;
  }
  .buttons {
    grid-template-columns: repeat(6, 1fr);
  }
  .jobs {
    grid-template-columns: repeat(4, 1fr);
  }
  small {
    display: block;
    font-size: 0.7rem;
  }
</style>
