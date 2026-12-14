<script lang="ts">
import { createForm } from '@tanstack/svelte-form';
import { toast } from 'svelte-sonner';
import { apiErrorMessage } from '#lib/api/error.ts';
import {
	createUsersUpdate,
	invalidateUsersGetAll,
} from '#lib/api/generated/index.ts';
import { UsersUpdateBody } from '#lib/api/generated/neptunaBackend.zod.ts';
import type { User } from '#lib/api/generated/schemas/user.ts';
import * as Dialog from '#lib/components/ui/dialog/index.ts';
import * as Form from '#lib/components/ui/form/index.ts';
import { queryClient } from '#lib/query.ts';
import ErrorNotice from '../error-notice.svelte';
import Button from '../ui/button/button.svelte';
import Input from '../ui/input/input.svelte';

let errorMessage = $state('');

const userUpdateMutation = createUsersUpdate(() => ({
	mutation: {
		onSuccess: async () => {
			open = false;

			toast.success('Password changed successfully');

			await invalidateUsersGetAll(queryClient);
		},
		onError: async (error) => {
			await invalidateUsersGetAll(queryClient);

			errorMessage = apiErrorMessage(error);
			toast.error(errorMessage);
		},
	},
}));

const form = createForm(() => ({
	validators: {
		onSubmit: UsersUpdateBody,
	},
	onSubmit: ({ value }) => {
		userUpdateMutation.mutate({
			userId: user.id,
			// @ts-expect-error tanstack form doesn't infer form types from zod schemas for some reason
			data: { password: value.password },
		});
	},
}));

let { open = $bindable(false), user }: { open?: boolean; user: User } =
	$props();
</script>

<Dialog.Root bind:open>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>Set password</Dialog.Title>
			<Dialog.Description>
				{user.username}
				will be signed out everywhere and has to sign in with the new password.
			</Dialog.Description>
		</Dialog.Header>
		<ErrorNotice error={errorMessage} />
		<form
			id="user-password-form"
			onsubmit={(e) => {
				e.preventDefault();
				form.handleSubmit();
			}}
			class="flex flex-col gap-6"
		>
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
			<Dialog.Footer>
				<Button type="submit" form="user-password-form">Update</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
