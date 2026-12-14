<script lang="ts">
import { toast } from 'svelte-sonner';
import { apiErrorMessage } from '#lib/api/error.ts';
import {
	createRolesGetAll,
	createUsersUpdate,
	invalidateUsersGetAll,
} from '#lib/api/generated/index.ts';
import type { User } from '#lib/api/generated/schemas/user.ts';
import { Label } from '#lib/components/ui/label/index.ts';
import * as Select from '#lib/components/ui/select/index.ts';
import { queryClient } from '#lib/query.ts';
import ErrorNotice from '../error-notice.svelte';
import Button from '../ui/button/button.svelte';
import * as Dialog from '../ui/dialog';

let { open = $bindable(false), user }: { open?: boolean; user: User } =
	$props();

let errorMessage = $state('');

const userUpdateMutation = createUsersUpdate(() => ({
	mutation: {
		onSuccess: async () => {
			open = false;

			toast.success('Role changed successfully');

			await invalidateUsersGetAll(queryClient);
		},
		onError: async (error) => {
			await invalidateUsersGetAll(queryClient);

			errorMessage = apiErrorMessage(error);
			toast.error(errorMessage);
		},
	},
}));

const roles = createRolesGetAll(() => ({
	perPage: 128,
}));

let roleId = $state('');

$effect(() => {
	if (!open) roleId = '';
});
</script>

<Dialog.Root bind:open>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>Change role</Dialog.Title>
			<Dialog.Description>
				Pick the role {user.username} should have
			</Dialog.Description>
		</Dialog.Header>
		<ErrorNotice error={errorMessage} />
		<div class="flex flex-col gap-2">
			<Label>Role</Label>
			<Select.Root type="single" bind:value={roleId}>
				<Select.Trigger class="w-full">
					<Select.Value placeholder="Select role" />
				</Select.Trigger>
				{#if roles.isSuccess}
					<Select.Content>
						{#each roles.data.data.roles as role (role.id)}
							<Select.Item value={role.id} label={role.name}
								>{role.name}</Select.Item
							>
						{/each}
					</Select.Content>
				{/if}
			</Select.Root>
		</div>
		<Dialog.Footer>
			<Button variant="outline" onclick={() => (open = false)}>Cancel</Button>
			<Button
				onclick={() =>
					userUpdateMutation.mutate({
						userId: user.id,
						data: { roleId: roleId },
					})}
			>
				Save
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
