<script lang="ts">
  import Button from '../sparks/Button.svelte';

  type Way = { readonly name: string; readonly go: () => unknown };
  type Step = Way & { readonly isOff?: boolean };
  type Props = {
    name: string;
    colour?: string;
    isPlaying?: boolean;
    before: Step;
    after: Step;
    /** Where all of them are. A touch on the name goes there. */
    all: Way;
  };
  /** What the page is about, with the one before it and the one after it. */
  const { name, colour, isPlaying = false, before, after, all }: Props = $props();
  /** More letters than there is room for on one line. */
  const LONG = 16;
</script>

<Button aria-label={before.name} disabled={before.isOff} onclick={() => before.go()}>◀</Button>
<button
  type="button"
  class={{ long: name.length > LONG }}
  aria-label="{all.name}, {name}"
  onclick={() => all.go()}
>
  <strong style:color={colour} class={{ playing: isPlaying }}>{name}</strong>
</button>
<Button aria-label={after.name} disabled={after.isOff} onclick={() => after.go()}>▶</Button>

<style>
  /* It looks like a title. A long name makes room for the buttons. */
  button[type] {
    flex: 0 1 auto;
    min-width: 44px;
    padding: 0;
    overflow: hidden;
    background: none;
    border: 0;
    box-shadow: none;
  }
  strong {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    padding: 0 0.3rem;
    border-radius: 6px;
    font-size: 1.4rem;
    line-height: 1.35;
  }
  /* It takes two lines, and leaves room for the hint beside it. */
  .long {
    max-width: 10.5rem;
  }
  .long > strong {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    font-size: 1.1rem;
    line-height: 1.2;
    white-space: normal;
  }
  .playing {
    outline: 2px solid currentColor;
    outline-offset: -2px;
  }
</style>
