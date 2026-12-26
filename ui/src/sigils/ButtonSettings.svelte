<script lang="ts">
  import { type Button as PanelButton, BUTTONS } from '../buttons.svelte';
  import { ALL_COMMANDS, COMMANDS } from '../commands';
  import type { Session } from '../session.svelte';

  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';
  import { comeIntoView } from '../steer';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { buttons } = $derived(session);

  let chosen = $state<PanelButton>('play');
  const job = $derived(buttons.jobOf(chosen));
</script>

<div>
  <header>
    <h2>Pick a button, then what it does</h2>
    <Button size="tight" onclick={session.commands.easy}>Open easier playing</Button>
  </header>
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
    <Scroll columns={3}>
      {#each ALL_COMMANDS as command (command)}
        {const isJob = $derived(job === command)}
        <Button
          size="tight"
          isOn={isJob}
          aria-pressed={isJob}
          onclick={() => {
            buttons.choose(chosen, command);
          }}
          {@attach isJob && comeIntoView}
        >
          {COMMANDS[command]}
        </Button>
      {/each}
    </Scroll>
  </section>
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr);
    gap: 0.5rem;
    min-height: 0;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  section {
    display: grid;
    gap: 0.3rem;
    min-height: 0;
  }
  .buttons {
    grid-template-columns: repeat(6, 1fr);
  }
  .buttons > :global(button) {
    padding-inline: 0.2rem;
  }
  /* So large that the last row in sight is cut off, and somebody sees that there are more. */
  .jobs :global(button) {
    min-height: 52px;
  }
  small {
    display: block;
    font-size: 0.8rem;
  }
</style>
