<script lang="ts">
import CopyIcon from '@lucide/svelte/icons/copy';
import { toast } from 'svelte-sonner';
import * as Dialog from '#lib/components/ui/dialog/index.ts';
import Button from '../ui/button/button.svelte';

async function copyToClipboard() {
	try {
		await navigator.clipboard.writeText(apiKey);

		toast.success('API key copied to clipboard successfully');
	} catch {
		toast.error('Failed to copy API key to clipboard. Please try again.');
	}
}

let {
	open = $bindable(false),
	apiKey,
	updated,
}: { open?: boolean; apiKey: string; updated?: boolean } = $props();
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="min-w-fit">
		<Dialog.Header>
			<Dialog.Title
				>API key {updated ? 'updated' : 'created'} successfully</Dialog.Title
			>
			<Dialog.Description>
				Your API key has been {updated ? 'updated' : 'created'} successfully.
				Make sure to copy and store it securely. You won't be able to view this
				token again. If you lose it, you'll need to reset it and generate a new
				one.
			</Dialog.Description>
		</Dialog.Header>
		<div
			class="flex items-center justify-between gap-3 rounded-md border bg-muted/50 px-3 py-2"
		>
			<code class="min-w-0 truncate font-mono text-sm">
				{apiKey}
			</code>
			<Button onclick={() => copyToClipboard()} variant="ghost" size="icon-sm"
				><CopyIcon /></Button
			>
		</div>
		<Dialog.Footer>
			<Button variant="outline" onclick={() => (open = false)}>Close</Button>
			<Button onclick={() => copyToClipboard()}>Copy</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
