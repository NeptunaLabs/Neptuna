<script lang="ts">
import { createForm } from '@tanstack/svelte-form';
import { toast } from 'svelte-sonner';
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

const form = createForm(() => ({
	defaultValues: {
		email: '',
		username: '',
		password: '',
		roleId: '',
		confirmPassword: '',
	},
	validators: {
		onSubmit: UsersCreateBodyExtended,
	},
	onSubmit: ({ value }) => {
		userCreateMutation.mutate({ data: value });
	},
}));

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
			onsubmit={(e) => {
				e.preventDefault();
				form.handleSubmit();
			}}
			class="flex flex-col gap-6"
		>
			<Form.Field of={form} name="email">
				{#snippet children(field)}
					<Form.Control>
						{#snippet children({ props })}
							<Form.Label>Email</Form.Label>
							<Input
								{...props}
								bind:value={() => field.state.value, field.handleChange}
								placeholder="user@example.com"
							/>
						{/snippet}
					</Form.Control>
					<Form.FieldErrors />
				{/snippet}
			</Form.Field>
			<Form.Field of={form} name="username">
				{#snippet children(field)}
					<Form.Control>
						{#snippet children({ props })}
							<Form.Label>Username</Form.Label>
							<Input
								{...props}
								bind:value={() => field.state.value, field.handleChange}
								placeholder="User"
							/>
						{/snippet}
					</Form.Control>
					<Form.FieldErrors />
				{/snippet}
			</Form.Field>
			<Form.Field of={form} name="roleId">
				{#snippet children(field)}
					<Form.Control>
						{#snippet children({ props })}
							<Form.Label>Role</Form.Label>
							<Select.Root
								{...props}
								type="single"
								bind:value={() => field.state.value, field.handleChange}
							>
								<Select.Trigger class="w-full" {...props}
									><Select.Value placeholder="Select a role" /></Select.Trigger
								>
								<Select.Content>
									<Select.Group>
										<Select.Label>Roles</Select.Label>
										{#if roles.isSuccess}
											{#each roles.data.data.roles as role (role.id)}
												<Select.Item value={role.id} label={role.name}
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
				{/snippet}
			</Form.Field>
			<Form.Field of={form} name="password">
				{#snippet children(field)}
					<Form.Control>
						{#snippet children({ props })}
							<Form.Label>Password</Form.Label>
							<Input
								{...props}
								bind:value={() => field.state.value, field.handleChange}
								placeholder="••••••••"
								type="password"
							/>
						{/snippet}
					</Form.Control>
					<Form.FieldErrors />
				{/snippet}
			</Form.Field>
			<Form.Field of={form} name="confirmPassword">
				{#snippet children(field)}
					<Form.Control>
						{#snippet children({ props })}
							<Form.Label>Confirm Password</Form.Label>
							<Input
								{...props}
								bind:value={() => field.state.value, field.handleChange}
								placeholder="••••••••"
								type="password"
							/>
						{/snippet}
					</Form.Control>
					<Form.FieldErrors />
				{/snippet}
			</Form.Field>
			<Dialog.Footer>
				<Button type="submit" form="user-create-form">Create</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
