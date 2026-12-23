<script lang="ts">
import { toast } from 'svelte-sonner';
import { defaults, superForm } from 'sveltekit-superforms';
import { zod4, zod4Client } from 'sveltekit-superforms/adapters';
import { apiErrorMessage } from '#lib/api/error.ts';
import {
	createApiKeysCreate,
	invalidateApiKeysGetAll,
} from '#lib/api/generated/apikeys/apikeys.ts';
import { ApiKeysCreateBody } from '#lib/api/generated/neptunaBackend.zod.ts';
import * as Dialog from '#lib/components/ui/dialog/index.ts';
import * as Field from '#lib/components/ui/field/index.ts';
import * as Form from '#lib/components/ui/form/index.ts';
import { queryClient } from '#lib/query.ts';
import ErrorNotice from '../error-notice.svelte';
import PermissionsPicker from '../permissions-picker.svelte';
import { buttonVariants } from '../ui/button';
import Button from '../ui/button/button.svelte';
import Input from '../ui/input/input.svelte';
import Switch from '../ui/switch/switch.svelte';
import ApiKeyExpirationSelect from './api-key-expiration-select.svelte';
import ApiKeySuccessDialog from './api-key-success-dialog.svelte';

let errorMessage = $state('');
let expirationDisabled = $state(false);
let apiKeySuccessDialogOpen = $state(false);

const apiKeyCreateMutation = createApiKeysCreate(() => ({
	mutation: {
		onSuccess: async () => {
			open = false;

			toast.success('API key created successfully');

			apiKeySuccessDialogOpen = true;

			await invalidateApiKeysGetAll(queryClient);
		},
		onError: async (error) => {
			await invalidateApiKeysGetAll(queryClient);

			errorMessage = apiErrorMessage(error);
			toast.error(errorMessage);
		},
	},
}));

const form = superForm(
	defaults(
		{ name: '', description: '', permissions: [], expiresIn: null },
		zod4(ApiKeysCreateBody),
	),
	{
		SPA: true,
		validators: zod4Client(ApiKeysCreateBody),
		onUpdate: ({ form }) => {
			if (form.valid) {
				apiKeyCreateMutation.mutate({
					data: {
						...form.data,
						expiresIn: expirationDisabled ? null : form.data.expiresIn,
					},
				});
			}
		},
	},
);

const { form: formData, enhance } = form;

let { open = $bindable(false) }: { open?: boolean } = $props();
</script>

<Dialog.Root bind:open>
	<Dialog.Trigger class={buttonVariants({ variant: 'default' })}>
		Create API key
	</Dialog.Trigger>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>Create API key</Dialog.Title>
			<Dialog.Description>
				Choose what actions this API key is allowed to perform
			</Dialog.Description>
		</Dialog.Header>
		<ErrorNotice error={errorMessage} />
		<form
			id="api-key-create-form"
			method="POST"
			use:enhance
			class="flex flex-col gap-6"
		>
			<Form.Field {form} name="name">
				<Form.Control>
					{#snippet children({ props })}
						<Form.Label>Name</Form.Label>
						<Input
							placeholder="API key name"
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
							placeholder="What this API key is for"
							{...props}
							bind:value={$formData.description}
						/>
					{/snippet}
				</Form.Control>
				<Form.FieldErrors />
			</Form.Field>
			<div class="flex flex-col gap-3">
				{#if !expirationDisabled}
					<Form.Field {form} name="expiresIn">
						<Form.Control>
							{#snippet children({ props })}
								<Form.Label>Expiration</Form.Label>
								<ApiKeyExpirationSelect
									bind:value={$formData.expiresIn}
									{...props}
								/>
							{/snippet}
						</Form.Control>
						<Form.FieldErrors />
					</Form.Field>
				{/if}
				<Field.Field
					orientation="horizontal"
					class="flex items-center justify-between rounded-lg border p-3"
				>
					<div class="flex flex-col gap-1">
						<Field.Label for="expiration-switch">No expiration</Field.Label>
						<p class="text-sm text-muted-foreground">
							This API key will remain valid until manually revoked.
						</p>
					</div>
					<Switch
						id="expiration-switch"
						size="sm"
						bind:checked={expirationDisabled}
					/>
				</Field.Field>
			</div>
			<Form.Fieldset {form} name="permissions">
				<Form.Legend>Permissions</Form.Legend>
				<PermissionsPicker bind:selected={$formData.permissions} />
				<Form.FieldErrors />
			</Form.Fieldset>
			<Dialog.Footer>
				<Button type="submit" form="api-key-create-form">Create</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>

{#if apiKeyCreateMutation.isSuccess}
	<ApiKeySuccessDialog
		bind:open={apiKeySuccessDialogOpen}
		apiKey={apiKeyCreateMutation.data.data.token}
	/>
{/if}
