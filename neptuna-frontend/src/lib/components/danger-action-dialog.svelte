<script lang="ts">
import type { ComponentProps } from 'svelte';
import * as Dialog from '#lib/components/ui/dialog/index.ts';
import ErrorNotice from './error-notice.svelte';
import Button from './ui/button/button.svelte';

let {
	open = $bindable(false),
	onConfirm,
	error,
	...props
}: ComponentProps<typeof Dialog.Root> & {
	onConfirm: () => void;
	error?: string;
} = $props();
</script>

<Dialog.Root bind:open {...props}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>Are you sure?</Dialog.Title>
			<Dialog.Description>
				This action cannot be undone. Please confirm.
			</Dialog.Description>
		</Dialog.Header>
		<ErrorNotice {error} />
		<Dialog.Footer>
			<Button variant="outline" onclick={() => (open = false)}> Cancel </Button>
			<Button
				onclick={() => {
					onConfirm();
				}}
			>
				Confirm
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
