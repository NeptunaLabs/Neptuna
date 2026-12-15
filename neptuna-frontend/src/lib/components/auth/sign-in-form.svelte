<script lang="ts">
import { toast } from 'svelte-sonner';
import { defaults, superForm } from 'sveltekit-superforms';
import { zod4, zod4Client } from 'sveltekit-superforms/adapters';
import { apiErrorMessage } from '#lib/api/error.ts';
import { createAuthSignIn } from '#lib/api/generated/index.ts';
import { AuthSignInBody } from '#lib/api/generated/neptunaBackend.zod.ts';
import * as Form from '#lib/components/ui/form/index.ts';
import { goto } from '$app/navigation';
import ErrorNotice from '../error-notice.svelte';
import Button from '../ui/button/button.svelte';
import Input from '../ui/input/input.svelte';

let errorMessage = $state('');

const signInMutation = createAuthSignIn(() => ({
	mutation: {
		onSuccess: () => goto('/dashboard'),
		onError: (error) => {
			errorMessage = apiErrorMessage(error);
			toast.error(errorMessage);
		},
	},
}));

const form = superForm(defaults(zod4(AuthSignInBody)), {
	SPA: true,
	validators: zod4Client(AuthSignInBody),
	onUpdate: ({ form }) => {
		if (form.valid) {
			signInMutation.mutate({ data: form.data });
		}
	},
});

const { form: formData, enhance } = form;
</script>

<form id="sign-in-form" method="POST" use:enhance class="flex flex-col gap-6">
	<div class="flex flex-col items-center gap-1 text-center">
		<span class="text-2xl font-bold">Sign in to your account</span>
		<p class="text-sm text-balance text-muted-foreground">
			Enter your credentials to access your account
		</p>
	</div>
	<ErrorNotice error={errorMessage} />
	<Form.Field {form} name="email">
		<Form.Control>
			{#snippet children({ props })}
				<Form.Label>Email</Form.Label>
				<Input
					placeholder="me@example.com"
					{...props}
					bind:value={$formData.email}
				/>
			{/snippet}
		</Form.Control>
		<Form.FieldErrors />
	</Form.Field>
	<Form.Field {form} name="password">
		<Form.Control>
			{#snippet children({ props })}
				<Form.Label class="flex justify-between">
					Password
					<a
						href="####"
						target="_blank"
						class="hover:underline underline-offset-4 text-muted-foreground hover:text-white transition-colors"
						>Forgot your password?</a
					>
				</Form.Label>
				<Input
					type="password"
					placeholder="••••••••"
					{...props}
					bind:value={$formData.password}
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
	</Form.Field>
</form>
