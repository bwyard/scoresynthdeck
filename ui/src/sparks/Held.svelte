<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';

  type Props = Pick<HTMLButtonAttributes, 'class' | 'style' | 'title' | 'tabindex'> & {
    label: string;
    /** It is held until this finger or key is let go. */
    onpress: (by: string) => void;
    /** A finger that is down already came to it. */
    onslide?: (by: string) => void;
    /** Says whether this key goes to another one beside it. */
    onmove?: (key: string) => boolean;
    children?: Snippet;
  };
  const { label, onpress, onslide, onmove, children, ...rest }: Props = $props();

  const finger = (event: PointerEvent) => `p${String(event.pointerId)}`;
</script>

<button
  {...rest}
  type="button"
  aria-label={label}
  onpointerdown={(event) => {
    if (onslide) event.currentTarget.releasePointerCapture(event.pointerId);
    onpress(finger(event));
  }}
  onpointerenter={(event) => {
    onslide?.(finger(event));
  }}
  onkeydown={(event) => {
    const hasMoved = onmove?.(event.key) ?? false;
    if (!hasMoved && event.key !== 'Enter') return;
    event.preventDefault();
    if (hasMoved) event.stopPropagation();
    else if (!event.repeat) onpress(event.code);
  }}
>
  {@render children?.()}
</button>

<style>
  button {
    padding: 0;
    touch-action: none;
  }
</style>
