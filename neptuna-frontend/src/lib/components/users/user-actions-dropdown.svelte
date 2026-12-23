<script lang="ts">
import EllipsisVerticalIcon from '@lucide/svelte/icons/ellipsis-vertical';
import { toast } from 'svelte-sonner';
import { apiErrorMessage } from '#lib/api/error.ts';
import {
	createUsersDelete,
	invalidateUsersGetAll,
} from '#lib/api/generated/index.ts';
import type { User } from '#lib/api/generated/schemas/user.ts';
import { queryClient } from '#lib/query.ts';
import DangerActionDialog from '../danger-action-dialog.svelte';
import * as DropdownMenu from '../ui/dropdown-menu';
import UserPasswordDialog from './user-password-dialog.svelte';
import UserRoleDialog from './user-role-dialog.svelte';

let {
	open = $bindable(false),
	user,
	self,
}: { open?: boolean; user: User; self: boolean } = $props();

let errorMessage = $state('');
let deleteDialogOpen = $state(false);
let roleDialogOpen = $state(false);
let passwordDialogOpen = $state(false);

const userDeleteMutation = createUsersDelete(() => ({
	mutation: {
		onSuccess: async () => {
			deleteDialogOpen = false;

			toast.success('User deleted successfully');

			await invalidateUsersGetAll(queryClient);
		},
		onError: async (error) => {
			await invalidateUsersGetAll(queryClient);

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
				disabled={self || user.owner}
				onclick={() => (roleDialogOpen = true)}
			>
				Change role
			</DropdownMenu.Item>
			<DropdownMenu.Item
				disabled={self || user.owner}
				onclick={() => (passwordDialogOpen = true)}
			>
				Set password
			</DropdownMenu.Item>
			<DropdownMenu.Separator />
			<DropdownMenu.Item
				disabled={self || user.owner}
				onclick={() => (deleteDialogOpen = true)}
			>
				Delete
			</DropdownMenu.Item>
		</DropdownMenu.Group>
	</DropdownMenu.Content>
</DropdownMenu.Root>

<DangerActionDialog
	bind:open={deleteDialogOpen}
	onConfirm={() => userDeleteMutation.mutate({ userId: user.id })}
	error={errorMessage}
/>
<UserRoleDialog bind:open={roleDialogOpen} {user} />
<UserPasswordDialog bind:open={passwordDialogOpen} {user} />
