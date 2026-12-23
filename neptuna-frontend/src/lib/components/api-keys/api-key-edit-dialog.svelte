<script lang="ts">
import { untrack } from 'svelte';
import { toast } from 'svelte-sonner';
import { defaults, superForm } from 'sveltekit-superforms';
import { zod4, zod4Client } from 'sveltekit-superforms/adapters';
import { apiErrorMessage } from '#lib/api/error.ts';
import {
	createApiKeysUpdate,
	invalidateApiKeysGetAll,
} from '#lib/api/generated/index.ts';
import { ApiKeysUpdateBody } from '#lib/api/generated/neptunaBackend.zod.ts';
import type { ApiKey } from '#lib/api/generated/schemas/apiKey.ts';
import type { Permission } from '#lib/api/generated/schemas/permission.ts';
import * as Dialog from '#lib/components/ui/dialog/index.ts';
import * as Field from '#lib/components/ui/field/index.ts';
import * as Form from '#lib/components/ui/form/index.ts';
import { queryClient } from '#lib/query.ts';
import ErrorNotice from '../error-notice.svelte';
import PermissionsPicker from '../permissions-picker.svelte';
import Button from '../ui/button/button.svelte';
import Input from '../ui/input/input.svelte';
import Switch from '../ui/switch/switch.svelte';
import ApiKeyExpirationSelect from './api-key-expiration-select.svelte';

let errorMessage = $state('');
let permissions = $state<Permission[]>(untrack(() => [...apiKey.permissions]));
let expirationDisabled = $state(false);

const apiKeyUpdateMutation = createApiKeysUpdate(() => ({
	mutation: {
		onSuccess: async () => {
			open = false;

			toast.success('API Key updated successfully');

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
		untrack(() => ({
			name: apiKey.name,
			description: apiKey.description,
			permissions: apiKey.permissions,
		})),
		zod4(ApiKeysUpdateBody),
	),
	{
		SPA: true,
		validators: zod4Client(ApiKeysUpdateBody),
		onUpdate: ({ form }) => {
			if (form.valid) {
				apiKeyUpdateMutation.mutate({
					apiKeyId: apiKey.id,
					data: {
						...form.data,
						permissions,
						expiresAt: expirationDisabled ? null : form.data.expiresAt,
					},
				});
			}
		},
	},
);

const { form: formData, enhance } = form;

let { open = $bindable(false), apiKey }: { open?: boolean; apiKey: ApiKey } =
	$props();
</script>

<Dialog.Root bind:open>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>Edit {apiKey.name}</Dialog.Title>
			<Dialog.Description>
				Change what this API key is allowed to do
			</Dialog.Description>
		</Dialog.Header>
		<ErrorNotice error={errorMessage} />
		<form
			id="api-key-update-form"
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
					<Form.Field {form} name="expiresAt">
						<Form.Control>
							{#snippet children({ props })}
								<Form.Label>Expiration</Form.Label>
								<ApiKeyExpirationSelect
									bind:value={$formData.expiresAt}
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
				<PermissionsPicker bind:selected={permissions} />
				<Form.FieldErrors />
			</Form.Fieldset>
			<Dialog.Footer>
				<Button type="submit" form="api-key-update-form">Update</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
