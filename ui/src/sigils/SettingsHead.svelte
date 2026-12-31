<script lang="ts">
  import type { Session } from '../session.svelte';
  import { after, nameOf, type SettingsPage } from '../settings';
  import Button from '../sparks/Button.svelte';
  import Where from '../glyphs/Where.svelte';

  type Props = { session: Session; page: SettingsPage; next: string };
  /** The top of a page of Settings, with the way back to the list and on to the next page. */
  const { session, page, next }: Props = $props();
</script>

<Where news={session.news} path={['Menu', 'Settings', nameOf(page)]} {next}>
  <Button onclick={session.commands.settings}>All settings</Button>
  <Button onclick={() => session.show(after(page))}>Next</Button>
</Where>
