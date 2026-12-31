<script lang="ts">
  import Button from '../sparks/Button.svelte';
  import TitleButton from './TitleButton.svelte';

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
    isTight?: boolean;
  };
  /** What the page is about, with the one before it and the one after it. */
  const { name, colour, isPlaying = false, before, after, all, isTight = false }: Props = $props();
</script>

<Button aria-label={before.name} disabled={before.isOff} onclick={() => before.go()}>◀</Button>
<TitleButton {name} opens={all.name} onclick={all.go} {colour} {isPlaying} {isTight} />
<Button aria-label={after.name} disabled={after.isOff} onclick={() => after.go()}>▶</Button>
