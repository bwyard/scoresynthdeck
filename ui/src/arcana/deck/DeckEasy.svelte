<script lang="ts">
  import { SETTINGS } from '../../easy';
  import { playingText } from '../../repeating.svelte';
  import Repeat from '../../sigils/Repeat.svelte';
  import RobotWords from '../../sigils/RobotWords.svelte';
  import SettingsHead from '../../sigils/SettingsHead.svelte';
  import type { Session } from '../../session.svelte';
  import Button from '../../sparks/Button.svelte';
  import ChoiceBox from '../../sparks/ChoiceBox.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { easy, repeating, talking } = $derived(session);
  const now = $derived(playingText(easy.text, repeating.text, talking.text));
  const turnOff = () => {
    if (easy.text) easy.turnOff();
    if (repeating.isOn) repeating.turnOff();
    if (talking.isOn) talking.turn(false);
  };
</script>

<div class="page">
  <SettingsHead {session} page="easy" next="For the piano keys" />
  <section aria-label="Easier playing">
    {#each SETTINGS as setting (setting.name)}
      <div class="setting">
        <span>{setting.name}</span>
        <ChoiceBox
          label={setting.name}
          choices={setting.choices.map((name) => ({ name }))}
          at={easy.at(setting)}
          onchange={(at) => {
            easy.choose(setting, at);
          }}
        />
      </div>
    {/each}
  </section>
  <Repeat {session} />
  <RobotWords {session} />
  <footer role="group" aria-label="Bottom bar">
    <p>{now ? `Now: ${now}` : 'Every key plays its own note.'}</p>
    <Button onclick={turnOff} disabled={!now}>Turn all off</Button>
  </footer>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto auto auto;
    gap: 0.4rem;
    min-height: 0;
  }
  section {
    display: grid;
    grid-template-columns: 1fr 1fr;
    grid-auto-flow: column;
    grid-template-rows: repeat(3, auto);
    align-content: space-evenly;
    /* The small screens that are only there to compare have less room. */
    overflow-y: auto;
    gap: 0.3rem 1.5rem;
  }
  .setting {
    display: grid;
    grid-template-columns: 1fr 160px;
    align-items: center;
    gap: 0.6rem;
  }
  footer {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 0.6rem;
  }
  p {
    margin: 0;
  }
</style>
