<script lang="ts">
import * as Sidebar from '#lib/components/ui/sidebar/index.ts';
import Favicon from '../favicon.svelte';
</script>

<Sidebar.Menu>
	<Sidebar.MenuItem class="flex items-center justify-center gap-2 px-5 py-2">
		<div
			class="flex transition-all justify-center items-center size-10 dark:bg-white bg-black rounded-lg"
		>
			<Favicon class="size-6! dark:text-black text-white" />
		</div>
		<div class="grid flex-1 text-start">
			<span class="truncate font-semibold text-xl">Neptuna</span>
		</div>
	</Sidebar.MenuItem>
</Sidebar.Menu>
