<script lang="ts">
import './layout.css';
import { QueryClientProvider } from '@tanstack/svelte-query';
import { ModeWatcher } from 'mode-watcher';
import favicon from '#lib/assets/favicon.svg';
import { Toaster } from '#lib/components/ui/sonner/index.ts';
import { queryClient } from '#lib/query.ts';

const { children } = $props();
</script>

<svelte:head>
	<link rel="icon" href={favicon}>
	<title>Neptuna</title>
</svelte:head>

<QueryClientProvider client={queryClient}>
	<ModeWatcher defaultMode="dark" />
	<Toaster position="bottom-right" />
	<div
		class="w-screen h-screen selection:bg-black selection:text-white dark:selection:bg-white dark:selection:text-black overflow-x-hidden overflow-y-auto"
	>
		{@render children?.()}
	</div>
</QueryClientProvider>
