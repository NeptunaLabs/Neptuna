<script lang="ts">
import { createForm } from '@tanstack/svelte-form';
import { toast } from 'svelte-sonner';
import { apiErrorMessage } from '#lib/api/error.ts';
import {
	createOrganizationsCreate,
	invalidateOrganizationsGetAll,
} from '#lib/api/generated/index.ts';
import { OrganizationsCreateBody } from '#lib/api/generated/neptunaBackend.zod.ts';
import * as Dialog from '#lib/components/ui/dialog/index.ts';
import * as Form from '#lib/components/ui/form/index.ts';
import { queryClient } from '#lib/query.ts';
import ErrorNotice from '../error-notice.svelte';
import Button from '../ui/button/button.svelte';
import Input from '../ui/input/input.svelte';

let errorMessage = $state('');

const organizationCreateMutation = createOrganizationsCreate(() => ({
	mutation: {
		onSuccess: async () => {
			open = false;
			toast.success('Organization created successfully');
			await invalidateOrganizationsGetAll(queryClient);
		},
		onError: async (error) => {
			await invalidateOrganizationsGetAll(queryClient);

			errorMessage = apiErrorMessage(error);
			toast.error(errorMessage);
		},
	},
}));

const form = createForm(() => ({
	defaultValues: {
		name: '',
	},
	validators: {
		onSubmit: OrganizationsCreateBody,
	},
	onSubmit: ({ value }) => {
		organizationCreateMutation.mutate({ data: value });
	},
}));

let { open = $bindable(false) }: { open?: boolean } = $props();
</script>

<Dialog.Root bind:open>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>Create Organization</Dialog.Title>
			<Dialog.Description> Create a new organization </Dialog.Description>
		</Dialog.Header>
		<ErrorNotice error={errorMessage} />
		<form
			id="organizations-create-form"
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
								placeholder="Organization"
							/>
						{/snippet}
					</Form.Control>
					<Form.FieldErrors />
				{/snippet}
			</Form.Field>
			<Dialog.Footer>
				<Button type="submit" form="organizations-create-form">Create</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
