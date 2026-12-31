<script lang="ts">
  import { orderOf, partNote, placeWords } from '../arranging';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';
  import { comeIntoView } from '../steer';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { arranging, more, tape } = $derived(session);
  const isTyping = $derived(more.box === 'ownName');
  const places = $derived(
    orderOf(tape.song).map((place, at) => ({
      ...placeWords(tape.song, place, at),
      note: at === tape.waiting ? 'at the next bar' : partNote(tape.song, at),
      isChosen: at === arranging.at,
      hasMark: at === tape.waiting || at === tape.place,
    })),
  );
  const pick = (at: number) => {
    session.calm.use('build');
    void arranging.pick(at);
  };
</script>

<Scroll columns={4} name="All parts">
  {#each places as { title, note, name, isChosen, hasMark }, at (at)}
    <Button
      isOn={isChosen}
      {hasMark}
      aria-pressed={isChosen}
      aria-label={name}
      note={note || undefined}
      {@attach isTyping && isChosen && comeIntoView}
      onclick={() => {
        pick(at);
      }}><b>{at + 1} {title}</b></Button
    >
  {/each}
</Scroll>

<style>
  b {
    font-size: 1.15rem;
    font-weight: 600;
  }
</style>
