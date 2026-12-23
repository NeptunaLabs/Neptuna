<script lang="ts">
import EllipsisVerticalIcon from '@lucide/svelte/icons/ellipsis-vertical';
import { toast } from 'svelte-sonner';
import { apiErrorMessage } from '#lib/api/error.ts';
import {
	createApiKeyInvalidate,
	createApiKeysReset,
	invalidateApiKeysGetAll,
} from '#lib/api/generated/index.ts';
import type { ApiKey } from '#lib/api/generated/schemas/index.ts';
import { queryClient } from '#lib/query.ts';
import DangerActionDialog from '../danger-action-dialog.svelte';
import * as DropdownMenu from '../ui/dropdown-menu';
import ApiKeyEditDialog from './api-key-edit-dialog.svelte';
import ApiKeySuccessDialog from './api-key-success-dialog.svelte';

let { open = $bindable(false), apiKey }: { open?: boolean; apiKey: ApiKey } =
	$props();

let errorMessage = $state('');
let deleteConfirmDialogOpen = $state(false);
let tokenResetConfirmDialogOpen = $state(false);
let editDialogOpen = $state(false);
let successDialogOpen = $state(false);

const apiKeyTokenResetMutation = createApiKeysReset(() => ({
	mutation: {
		onSuccess: async () => {
			tokenResetConfirmDialogOpen = false;

			toast.success('API token has been successfully regenerated');

			successDialogOpen = true;

			await invalidateApiKeysGetAll(queryClient);
		},
		onError: async (error) => {
			await invalidateApiKeysGetAll(queryClient);

			errorMessage = apiErrorMessage(error);
			toast.error(errorMessage);
		},
	},
}));

const apiKeyInvalidateMutation = createApiKeyInvalidate(() => ({
	mutation: {
		onSuccess: async () => {
			deleteConfirmDialogOpen = false;

			toast.success('API key invalidated successfully');

			await invalidateApiKeysGetAll(queryClient);
		},
		onError: async (error) => {
			await invalidateApiKeysGetAll(queryClient);

			errorMessage = apiErrorMessage(error);
			toast.error(errorMessage);
		},
	},
}));
</script>

<DropdownMenu.Root bind:open>
	<DropdownMenu.Trigger
		class="size-6 rounded-full flex items-center justify-center"
	>
		<EllipsisVerticalIcon class="size-4" />
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="min-w-fit!">
		<DropdownMenu.Label>Actions</DropdownMenu.Label>
		<DropdownMenu.Group>
			<DropdownMenu.Item onclick={() => (editDialogOpen = true)}>
				Edit
			</DropdownMenu.Item>
			<DropdownMenu.Separator />
			<DropdownMenu.Item onclick={() => (tokenResetConfirmDialogOpen = true)}>
				Regenerate token
			</DropdownMenu.Item>
			<DropdownMenu.Item onclick={() => (deleteConfirmDialogOpen = true)}>
				Invalidate
			</DropdownMenu.Item>
		</DropdownMenu.Group>
	</DropdownMenu.Content>
</DropdownMenu.Root>

<DangerActionDialog
	bind:open={deleteConfirmDialogOpen}
	onConfirm={() => apiKeyInvalidateMutation.mutate({ apiKeyId: apiKey.id })}
	error={errorMessage}
/>

<DangerActionDialog
	bind:open={tokenResetConfirmDialogOpen}
	onConfirm={() => apiKeyTokenResetMutation.mutate({ apiKeyId: apiKey.id })}
	error={errorMessage}
/>

<ApiKeyEditDialog bind:open={editDialogOpen} {apiKey} />

{#if apiKeyTokenResetMutation.isSuccess}
	<ApiKeySuccessDialog
		bind:open={successDialogOpen}
		apiKey={apiKeyTokenResetMutation.data.data.token}
		updated={true}
	/>
{/if}
