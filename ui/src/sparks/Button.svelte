<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';

  type Props = Omit<HTMLButtonAttributes, 'class' | 'type'> & {
    isOn?: boolean;
    /** Red, while something is recorded. */
    isRecording?: boolean;
    /** `tight` is for lists of many, `small` for what is seldom needed. */
    size?: 'normal' | 'small' | 'tight';
    isLeft?: boolean;
    /** The line that the chosen pad has too: what plays now is in here. */
    hasMark?: boolean;
    /** A few words under the name. The computer has room for them, the real buttons do not. */
    note?: string | undefined;
    children: Snippet;
  };
  const {
    isOn = false,
    isRecording = false,
    size = 'normal',
    isLeft = false,
    hasMark = false,
    note,
    children,
    ...rest
  }: Props = $props();
</script>

<!-- How every button looks is in app.css. This has the few ways in which they differ. -->
<button
  {...rest}
  type="button"
  class={[size, { on: isOn, recording: isRecording, left: isLeft, marked: hasMark, noted: note }]}
>
  {@render children()}
  {#if note}<small aria-hidden="true">{note}</small>{/if}
</button>

<style>
  .recording {
    background: #b52f2f;
  }
  .small {
    padding: 0.2rem 0.6rem;
  }
  .tight {
    padding: 0 0.2rem;
    font-size: 0.78rem;
    line-height: 1.05;
  }
  .marked {
    box-shadow: inset 0 0 0 2px var(--accent);
  }
  .noted {
    padding-block: 0.1rem;
    line-height: 1.2;
  }
  small {
    display: block;
    font-size: 0.65rem;
    white-space: nowrap;
    opacity: 0.8;
  }
  .left {
    padding-inline: 0.4rem;
    text-align: left;
  }
</style>
