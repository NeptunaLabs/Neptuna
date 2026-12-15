<script lang="ts">
import { toast } from 'svelte-sonner';
import { defaults, superForm } from 'sveltekit-superforms';
import { zod4, zod4Client } from 'sveltekit-superforms/adapters';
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

const form = superForm(defaults(zod4(OrganizationsCreateBody)), {
	id: 'organization-create',
	SPA: true,
	validators: zod4Client(OrganizationsCreateBody),
	onUpdate: ({ form }) => {
		if (form.valid) {
			organizationCreateMutation.mutate({
				data: form.data,
			});
		}
	},
});

const { form: formData, enhance } = form;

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
			method="POST"
			use:enhance
			class="flex flex-col gap-6"
		>
			<Form.Field {form} name="name">
				<Form.Control>
					{#snippet children({ props })}
						<Form.Label>Name</Form.Label>
						<Input
							placeholder="Organization Name"
							{...props}
							bind:value={$formData.name}
						/>
					{/snippet}
				</Form.Control>
				<Form.FieldErrors />
			</Form.Field>
			<Dialog.Footer>
				<Button type="submit" form="organizations-create-form">Create</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
