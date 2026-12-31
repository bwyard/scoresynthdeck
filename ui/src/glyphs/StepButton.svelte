<script lang="ts">
  import type { Snippet } from 'svelte';
  import { chanceText } from '../listing';

  type Props = {
    label: string;
    isStrong: boolean;
    isOn: boolean;
    isNow: boolean;
    isSometimes?: boolean;
    chance?: number | undefined;
    after?: number;
    onpress?: () => void;
    onclick: () => void;
    mark: string | number;
    children?: Snippet;
  };
  const {
    label,
    isStrong,
    isOn,
    isNow,
    chance,
    isSometimes = chance !== undefined,
    after = 0,
    onpress,
    onclick,
    mark,
    children,
  }: Props = $props();
</script>

<button
  type="button"
  class={{ strong: isStrong, on: isOn, sometimes: isSometimes, now: isNow }}
  aria-label={label}
  aria-pressed={isOn}
  onpointerdown={onpress}
  {onclick}
>
  <span>
    {mark}{#if chance !== undefined}<small>{chanceText(chance)}</small>{/if}{#if after}<em
        >+{after}</em
      >{/if}
  </span>
  {@render children?.()}
</button>

<style>
  button {
    display: grid;
    align-content: center;
    justify-items: center;
    gap: 0.2rem;
    min-width: 0;
    padding: 0;
    font-size: 1rem;
    background: var(--step, var(--button));
  }
  .strong {
    background: var(--strong, #5d5669);
  }
  .on {
    background: var(--colour);
  }
  .sometimes {
    border: 2px dashed #1d1b22;
  }
  small {
    margin-left: 0.3em;
    font-size: 0.75em;
  }
  em {
    margin-left: 0.3em;
    padding: 0 0.3em;
    color: #1d1b22;
    background: var(--colour);
    border-radius: 0.3em;
    font-style: normal;
    font-weight: bold;
  }
  .on em {
    color: #fff;
    background: #1d1b22;
  }
  .now {
    box-shadow: inset 0 0 0 3px #fff;
  }
</style>
