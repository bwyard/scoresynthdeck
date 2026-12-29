import { tick } from 'svelte';

/** Lets the arrows go on in a box that opened over the page, and where they were when it closes. */
export const goInto = (first: string) => (box: HTMLElement) => {
  const from = box.closest('.device')?.querySelector<HTMLElement>('[data-at]');
  box.querySelector<HTMLElement>(first)?.focus();
  return () => {
    void tick().then(() => {
      if (from?.isConnected && document.activeElement === document.body) from.focus();
    });
  };
};
