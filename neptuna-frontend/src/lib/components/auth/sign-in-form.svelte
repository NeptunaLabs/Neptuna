<script lang="ts">
import { createForm } from '@tanstack/svelte-form';
import { toast } from 'svelte-sonner';
import { apiErrorMessage } from '#lib/api/error.ts';
import { createAuthSignIn } from '#lib/api/generated/index.ts';
import { AuthSignInBody } from '#lib/api/generated/neptunaBackend.zod.ts';
import * as Form from '#lib/components/ui/form/index.ts';
import { goto } from '$app/navigation';
import ErrorNotice from '../error-notice.svelte';
import Button from '../ui/button/button.svelte';
import Input from '../ui/input/input.svelte';

let errorMessage = $state('');

const signIpMutation = createAuthSignIn(() => ({
	mutation: {
		onSuccess: () => goto('/dashboard'),
		onError: (error) => {
			errorMessage = apiErrorMessage(error);
			toast.error(errorMessage);
		},
	},
}));

const form = createForm(() => ({
	defaultValues: {
		email: '',
		password: '',
	},
	validators: {
		onSubmit: AuthSignInBody,
	},
	onSubmit: ({ value }) => {
		signIpMutation.mutate({ data: value });
	},
}));
</script>

<form
	id="sign-in-form"
	onsubmit={(e) => {
		e.preventDefault();
		form.handleSubmit();
	}}
	class="flex flex-col gap-6"
>
	<div class="flex flex-col items-center gap-1 text-center">
		<span class="text-2xl font-bold">Sign in to your account</span>
		<p class="text-sm text-balance text-muted-foreground">
			Enter your credentials to access your account
		</p>
	</div>
	<ErrorNotice error={errorMessage} />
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
			<Button type="submit" form="sign-in-form" class="w-full">Sign up</Button>
			<div class="w-full text-center text-muted-foreground text-sm">
				Don't have an account?
				<a
					href="/auth/sign-up"
					class="underline underline-offset-4 text-muted-foreground hover:text-white transition-colors"
					>Sign up</a
				>
			</div>
		{/snippet}
	</Form.Field>
</form>
