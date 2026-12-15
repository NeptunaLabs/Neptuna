<script lang="ts">
import { untrack } from 'svelte';
import { toast } from 'svelte-sonner';
import { defaults, superForm } from 'sveltekit-superforms';
import { zod4, zod4Client } from 'sveltekit-superforms/adapters';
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
let permissions = $state<Permission[]>(untrack(() => [...role.permissions]));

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

const form = superForm(
	defaults(
		untrack(() => ({ description: role.description })),
		zod4(RolesUpdateBody),
	),
	{
		SPA: true,
		validators: zod4Client(RolesUpdateBody),
		onUpdate: ({ form }) => {
			if (form.valid) {
				roleUpdateMutation.mutate({
					roleId: role.id,
					data: { description: form.data.description, permissions },
				});
			}
		},
	},
);

const { form: formData, enhance } = form;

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
			method="POST"
			use:enhance
			class="flex flex-col gap-6"
		>
			<Form.Field {form} name="description">
				<Form.Control>
					{#snippet children({ props })}
						<Form.Label>Description</Form.Label>
						<Input
							placeholder="What this role is for"
							{...props}
							bind:value={$formData.description}
						/>
					{/snippet}
				</Form.Control>
				<Form.FieldErrors />
			</Form.Field>
			<Form.Fieldset {form} name="permissions">
				<Form.Legend>Permissions</Form.Legend>
				<RolePermissionsPicker bind:selected={permissions} />
				<Form.FieldErrors />
			</Form.Fieldset>
			<Dialog.Footer>
				<Button type="submit" form="role-update-form">Create</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
