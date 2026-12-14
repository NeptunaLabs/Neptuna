<script lang="ts">
import { createForm } from '@tanstack/svelte-form';
import { toast } from 'svelte-sonner';
import { apiErrorMessage } from '#lib/api/error.ts';
import {
	createRolesCreate,
	invalidateRolesGetAll,
} from '#lib/api/generated/index.ts';
import { RolesCreateBody } from '#lib/api/generated/neptunaBackend.zod.ts';
import type { Permission } from '#lib/api/generated/schemas/permission.ts';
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

const form = createForm(() => ({
	defaultValues: {
		name: '',
		description: '',
		permissions: [],
	} as {
		name: string;
		description?: string | null;
		permissions: Permission[];
	},
	validators: {
		onSubmit: RolesCreateBody,
	},
	onSubmit: ({ value }) => {
		roleCreateMutation.mutate({ data: value });
	},
}));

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
			onsubmit={(e) => {
				e.preventDefault();
				form.handleSubmit();
			}}
			class="flex flex-col gap-6"
		>
			<Form.Field of={form} name="name">
				{#snippet children(field)}
					<Form.Control>
						{#snippet children({ props })}
							<Form.Label>Name</Form.Label>
							<Input
								{...props}
								bind:value={() => field.state.value, field.handleChange}
								placeholder="Name"
							/>
						{/snippet}
					</Form.Control>
					<Form.FieldErrors />
				{/snippet}
			</Form.Field>
			<Form.Field of={form} name="description">
				{#snippet children(field)}
					<Form.Control>
						{#snippet children({ props })}
							<Form.Label>Name</Form.Label>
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
						bind:selected={() => field.state.value, field.handleChange}
					/>
					<Form.FieldErrors />
				{/snippet}
			</Form.Fieldset>
			<Dialog.Footer>
				<Button type="submit" form="role-create-form">Create</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
