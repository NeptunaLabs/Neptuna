<script lang="ts">
import { createForm } from '@tanstack/svelte-form';
import { toast } from 'svelte-sonner';
import { apiErrorMessage } from '#lib/api/error.ts';
import {
	createRolesUpdate,
	invalidateRolesGetAll,
} from '#lib/api/generated/index.ts';
import { RolesUpdateBody } from '#lib/api/generated/neptunaBackend.zod.ts';
import type { Permission } from '#lib/api/generated/schemas/permission.ts';
import type { Role } from '#lib/api/generated/schemas/role.ts';
import * as Dialog from '#lib/components/ui/dialog/index.ts';
import * as Form from '#lib/components/ui/form/index.ts';
import { queryClient } from '#lib/query.ts';
import ErrorNotice from '../error-notice.svelte';
import Button from '../ui/button/button.svelte';
import Input from '../ui/input/input.svelte';
import RolePermissionsPicker from './role-permissions-picker.svelte';

let errorMessage = $state('');

const roleUpdateMutation = createRolesUpdate(() => ({
	mutation: {
		onSuccess: async () => {
			open = false;

			toast.success('Role updated successfully');

			await invalidateRolesGetAll(queryClient);
		},
		onError: async (error) => {
			await invalidateRolesGetAll(queryClient);

			errorMessage = apiErrorMessage(error);
			toast.error(errorMessage);
		},
	},
}));

const form = createForm(() => ({
	defaultValues: {
		description: role.description,
		permissions: role.permissions,
	} as {
		description?: string | null;
		permissions?: Permission[] | null;
	},
	validators: {
		onSubmit: RolesUpdateBody,
	},
	onSubmit: ({ value }) => {
		roleUpdateMutation.mutate({ roleId: role.id, data: value });
	},
}));

let { open = $bindable(false), role }: { open?: boolean; role: Role } =
	$props();
</script>

<Dialog.Root bind:open>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>Edit {role.name}</Dialog.Title>
			<Dialog.Description>
				Change what this role is allowed to do
			</Dialog.Description>
		</Dialog.Header>
		<ErrorNotice error={errorMessage} />
		<form
			id="role-update-form"
			onsubmit={(e) => {
				e.preventDefault();
				form.handleSubmit();
			}}
			class="flex flex-col gap-6"
		>
			<Form.Field of={form} name="description">
				{#snippet children(field)}
					<Form.Control>
						{#snippet children({ props })}
							<Form.Label>Description</Form.Label>
							<Input
								{...props}
								bind:value={() => field.state.value, field.handleChange}
								placeholder="Description"
							/>
						{/snippet}
					</Form.Control>
					<Form.FieldErrors />
				{/snippet}
			</Form.Field>
			<Form.Fieldset of={form} name="permissions">
				{#snippet children(field)}
					<Form.Legend>Permissions</Form.Legend>
					<RolePermissionsPicker
						bind:selected={
							() => field.state.value as Permission[],
							field.handleChange
						}
					/>
					<Form.FieldErrors />
				{/snippet}
			</Form.Fieldset>
			<Dialog.Footer>
				<Button type="submit" form="role-update-form">Create</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
