<script lang="ts">
import { toast } from 'svelte-sonner';
import { defaults, superForm } from 'sveltekit-superforms';
import { zod4, zod4Client } from 'sveltekit-superforms/adapters';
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

const form = superForm(defaults({ password: '' }, zod4(UsersUpdateBody)), {
	SPA: true,
	validators: zod4Client(UsersUpdateBody),
	onUpdate: ({ form }) => {
		if (form.valid) {
			userUpdateMutation.mutate({
				userId: user.id,
				data: { password: form.data.password },
			});
		}
	},
});

const { form: formData, enhance } = form;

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
			method="POST"
			use:enhance
			class="flex flex-col gap-6"
		>
			<Form.Field {form} name="password">
				<Form.Control>
					{#snippet children({ props })}
						<Form.Label>New password</Form.Label>
						<Input
							type="password"
							placeholder="At least 8 characters"
							{...props}
							bind:value={$formData.password}
						/>
					{/snippet}
				</Form.Control>
				<Form.FieldErrors />
			</Form.Field>
			<Dialog.Footer>
				<Button type="submit" form="user-password-form">Update</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
