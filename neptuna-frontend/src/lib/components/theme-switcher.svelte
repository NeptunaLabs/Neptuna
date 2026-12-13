<script lang="ts">
import MoonStarIcon from '@lucide/svelte/icons/moon-star';
import SunIcon from '@lucide/svelte/icons/sun';
import { mode, setMode } from 'mode-watcher';
import * as Button from '#lib/components/ui/button/index.ts';
</script>

<Button.Root
	class="text-xs p-1 size-8!"
	onclick={() => setMode(mode.current === 'light' ? 'dark' : 'light')}
	variant="outline"
>
	{#if mode.current === 'light'}
		<SunIcon class="size-4.5!" />
	{:else}
		<MoonStarIcon class="size-4.5!" />
	{/if}
</Button.Root>
