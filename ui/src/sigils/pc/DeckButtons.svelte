<script lang="ts">
  import { BUTTONS as CHOSEN } from '../../buttons.svelte';
  import { COMMANDS } from '../../commands';
  import { BUTTONS as DESIGNED, type Item } from '../../device/measurements';
  import type { Placer } from '../../placing';
  import type { Session } from '../../session.svelte';
  import { ARROWS } from '../../steer';

  type Props = {
    session: Session;
    buttons?: readonly Item[];
    arrows?: readonly Item[];
    place: Placer;
  };
  const { session, buttons = [], arrows = [], place }: Props = $props();

  const PANEL_BUTTONS = [...CHOSEN, 'octaveDown', 'octaveUp'] as const;
  /** By its name, because every layout has them in another order. */
  const jobOf = (name: string) =>
    PANEL_BUTTONS[DESIGNED.findIndex((button) => button.name === name)] ?? 'play';
  /** The word on a button is printed, so it stays when somebody gives the button another job. */
  const pressed = $derived(
    buttons.map((box) => {
      const own = jobOf(box.name);
      const command = session.buttons.jobOf(own) ?? own;
      const isOwn = command === own;
      return {
        box,
        label: isOwn ? box.name : `${box.name}, does ${COMMANDS[command]} now`,
        press: session.commands[command],
      };
    }),
  );
</script>

{#each pressed as { box, label, press } (box.name)}
  <button
    type="button"
    style={place(box)}
    aria-label={label}
    title={label === box.name ? undefined : label}
    onclick={() => press()}>{box.name}</button
  >
{/each}
{#each arrows as arrow, at (arrow.name)}
  <button
    type="button"
    class="arrow"
    style={place(arrow)}
    onmousedown={(event) => {
      // The place on the screen stays chosen.
      event.preventDefault();
    }}
    onpointerdown={({ button }) => {
      if (button === 0) session.arrows.press(ARROWS[at] ?? 'ok');
    }}
    onpointerup={() => {
      session.arrows.letGo(ARROWS[at] ?? 'ok');
    }}
    onpointerleave={session.arrows.forget}
    onpointercancel={session.arrows.forget}
    oncontextmenu={(event) => {
      // A finger that stays would open it.
      event.preventDefault();
    }}
    onclick={({ detail }) => {
      // A finger or the mouse was heard above. This is for a key and for a screen reader.
      if (detail === 0) session.pressButton(ARROWS[at] ?? 'ok');
    }}>{arrow.name}</button
  >
{/each}

<style>
  button {
    padding: 0;
    font-size: max(var(--words), 8px);
    line-height: 1;
    color: var(--paint-buttonWords);
    background: var(--paint-button);
    border: 1px solid #1a181e;
    border-bottom-width: 2px;
    border-radius: 12%;
    touch-action: manipulation;
  }
  button:active {
    filter: brightness(1.3);
  }
  .arrow {
    touch-action: none;
    font-size: max(calc(var(--words) * 1.5), 9px);
  }
</style>
