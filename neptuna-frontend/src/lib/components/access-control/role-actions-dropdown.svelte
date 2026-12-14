<script lang="ts">
import EllipsisVerticalIcon from '@lucide/svelte/icons/ellipsis-vertical';
import { toast } from 'svelte-sonner';
import { apiErrorMessage } from '#lib/api/error.ts';
import {
	createRolesDelete,
	invalidateRolesGetAll,
} from '#lib/api/generated/index.ts';
import type { Role } from '#lib/api/generated/schemas/index.ts';
import { queryClient } from '#lib/query.ts';
import DangerActionDialog from '../danger-action-dialog.svelte';
import * as DropdownMenu from '../ui/dropdown-menu';
import RoleEditDialog from './role-edit-dialog.svelte';

let { open = $bindable(false), role }: { open?: boolean; role: Role } =
	$props();

let errorMessage = $state('');
let deleteConfirmDialogOpen = $state(false);
let editDialogOpen = $state(false);

const roleDeleteMutation = createRolesDelete(() => ({
	mutation: {
		onSuccess: async () => {
			deleteConfirmDialogOpen = false;

			toast.success('Role deleted successfully');

			await invalidateRolesGetAll(queryClient);
		},
		onError: async (error) => {
			await invalidateRolesGetAll(queryClient);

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
			<DropdownMenu.Item
				disabled={role.system}
				onclick={() => (editDialogOpen = true)}
			>
				Edit
			</DropdownMenu.Item>
			<DropdownMenu.Separator />
			<DropdownMenu.Item
				disabled={role.system}
				onclick={() => (deleteConfirmDialogOpen = true)}
			>
				Delete
			</DropdownMenu.Item>
		</DropdownMenu.Group>
	</DropdownMenu.Content>
</DropdownMenu.Root>

<DangerActionDialog
	bind:open={deleteConfirmDialogOpen}
	onConfirm={() => roleDeleteMutation.mutate({ roleId: role.id })}
	error={errorMessage}
/>
{#if editDialogOpen}
	<RoleEditDialog bind:open={editDialogOpen} {role} />
{/if}
