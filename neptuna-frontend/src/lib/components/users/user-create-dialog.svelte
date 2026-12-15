<script lang="ts">
import { toast } from 'svelte-sonner';
import { defaults, superForm } from 'sveltekit-superforms';
import { zod4, zod4Client } from 'sveltekit-superforms/adapters';
import z from 'zod';
import { apiErrorMessage } from '#lib/api/error.ts';
import {
	createUsersCreate,
	invalidateUsersGetAll,
} from '#lib/api/generated/index.ts';
import { UsersCreateBody } from '#lib/api/generated/neptunaBackend.zod.ts';
import { createRolesGetAll } from '#lib/api/generated/roles/roles.ts';
import * as Dialog from '#lib/components/ui/dialog/index.ts';
import * as Form from '#lib/components/ui/form/index.ts';
import * as Select from '#lib/components/ui/select/index.ts';
import { queryClient } from '#lib/query.ts';
import ErrorNotice from '../error-notice.svelte';
import { buttonVariants } from '../ui/button';
import Button from '../ui/button/button.svelte';
import Input from '../ui/input/input.svelte';

let errorMessage = $state<string>('');

const userCreateMutation = createUsersCreate(() => ({
	mutation: {
		onSuccess: async () => {
			open = false;
			toast.success('User created successfully');
			await invalidateUsersGetAll(queryClient);
		},
		onError: async (error) => {
			await invalidateUsersGetAll(queryClient);

			errorMessage = apiErrorMessage(error);
			toast.error(errorMessage);
		},
	},
}));

const UsersCreateBodyExtended = UsersCreateBody.extend({
	confirmPassword: z.string(),
}).refine((data) => data.password === data.confirmPassword, {
	message: 'Passwords do not match',
	path: ['confirmPassword'],
});

const roles = createRolesGetAll(() => ({
	perPage: 128,
}));

const form = superForm(defaults(zod4(UsersCreateBodyExtended)), {
	SPA: true,
	validators: zod4Client(UsersCreateBodyExtended),
	onUpdate: ({ form }) => {
		if (form.valid) {
			userCreateMutation.mutate({
				data: form.data,
			});
		}
	},
});

const { form: formData, enhance } = form;

let { open = $bindable(false) }: { open?: boolean } = $props();
</script>

<Dialog.Root bind:open>
	<Dialog.Trigger class={buttonVariants({ variant: 'default' })}
		>Create User</Dialog.Trigger
	>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>Create User</Dialog.Title>
			<Dialog.Description> Create a new user </Dialog.Description>
		</Dialog.Header>
		<ErrorNotice error={errorMessage} />
		<form
			id="user-create-form"
			method="POST"
			use:enhance
			class="flex flex-col gap-6"
		>
			<Form.Field {form} name="username">
				<Form.Control>
					{#snippet children({ props })}
						<Form.Label>Username</Form.Label>
						<Input
							placeholder="Username"
							{...props}
							bind:value={$formData.username}
						/>
					{/snippet}
				</Form.Control>
				<Form.FieldErrors />
			</Form.Field>
			<Form.Field {form} name="email">
				<Form.Control>
					{#snippet children({ props })}
						<Form.Label>Email</Form.Label>
						<Input
							placeholder="user@example.com"
							{...props}
							bind:value={$formData.email}
						/>
					{/snippet}
				</Form.Control>
				<Form.FieldErrors />
			</Form.Field>
			<Form.Field {form} name="roleId">
				<Form.Control>
					{#snippet children({ props })}
						<Form.Label>Role</Form.Label>
						<Select.Root {...props} type="single" bind:value={$formData.roleId}>
							<Select.Trigger class="w-full" {...props}
								><Select.Value placeholder="Select a role" /></Select.Trigger
							>
							<Select.Content>
								<Select.Group>
									<Select.Label>Roles</Select.Label>
									{#if roles.isSuccess}
										{#each roles.data.data.roles as role (role.id)}
											<Select.Item value={String(role.id)} label={role.name}
												>{role.name}</Select.Item
											>
										{/each}
									{/if}
								</Select.Group>
							</Select.Content>
						</Select.Root>
					{/snippet}
				</Form.Control>
				<Form.FieldErrors />
			</Form.Field>
			<Form.Field {form} name="password">
				<Form.Control>
					{#snippet children({ props })}
						<Form.Label>Password</Form.Label>
						<Input
							placeholder="••••••••"
							type="password"
							{...props}
							bind:value={$formData.password}
						/>
					{/snippet}
				</Form.Control>
				<Form.FieldErrors />
			</Form.Field>
			<Form.Field {form} name="confirmPassword">
				<Form.Control>
					{#snippet children({ props })}
						<Form.Label>Confirm Password</Form.Label>
						<Input
							placeholder="••••••••"
							type="password"
							{...props}
							bind:value={$formData.confirmPassword}
						/>
					{/snippet}
				</Form.Control>
				<Form.FieldErrors />
			</Form.Field>
			<Dialog.Footer>
				<Button type="submit" form="user-create-form">Create</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
