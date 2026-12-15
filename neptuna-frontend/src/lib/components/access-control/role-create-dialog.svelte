<script lang="ts">
import { toast } from 'svelte-sonner';
import { defaults, superForm } from 'sveltekit-superforms';
import { zod4, zod4Client } from 'sveltekit-superforms/adapters';
import { apiErrorMessage } from '#lib/api/error.ts';
import {
	createRolesCreate,
	invalidateRolesGetAll,
} from '#lib/api/generated/index.ts';
import { RolesCreateBody } from '#lib/api/generated/neptunaBackend.zod.ts';
import * as Dialog from '#lib/components/ui/dialog/index.ts';
import * as Form from '#lib/components/ui/form/index.ts';
import { queryClient } from '#lib/query.ts';
import ErrorNotice from '../error-notice.svelte';
import { buttonVariants } from '../ui/button';
import Button from '../ui/button/button.svelte';
import Input from '../ui/input/input.svelte';
import RolePermissionsPicker from './role-permissions-picker.svelte';

let errorMessage = $state('');

const roleCreateMutation = createRolesCreate(() => ({
	mutation: {
		onSuccess: async () => {
			open = false;

			toast.success('Role created successfully');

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
		{ name: '', description: '', permissions: [] },
		zod4(RolesCreateBody),
	),
	{
		SPA: true,
		validators: zod4Client(RolesCreateBody),
		onUpdate: ({ form }) => {
			if (form.valid) {
				roleCreateMutation.mutate({ data: form.data });
			}
		},
	},
);

const { form: formData, enhance } = form;

let { open = $bindable(false) }: { open?: boolean } = $props();
</script>

<Dialog.Root bind:open>
	<Dialog.Trigger class={buttonVariants({ variant: 'default' })}>
		Create Role
	</Dialog.Trigger>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>Create Role</Dialog.Title>
			<Dialog.Description>
				Pick the permissions this role grants
			</Dialog.Description>
		</Dialog.Header>
		<ErrorNotice error={errorMessage} />
		<form
			id="role-create-form"
			method="POST"
			use:enhance
			class="flex flex-col gap-6"
		>
			<Form.Field {form} name="name">
				<Form.Control>
					{#snippet children({ props })}
						<Form.Label>Name</Form.Label>
						<Input
							placeholder="Role name"
							{...props}
							bind:value={$formData.name}
						/>
					{/snippet}
				</Form.Control>
				<Form.FieldErrors />
			</Form.Field>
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
				<RolePermissionsPicker bind:selected={$formData.permissions} />
				<Form.FieldErrors />
			</Form.Fieldset>
			<Dialog.Footer>
				<Button type="submit" form="role-create-form">Create</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
