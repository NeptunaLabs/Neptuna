<script lang="ts">
import { toast } from 'svelte-sonner';
import { defaults, superForm } from 'sveltekit-superforms';
import { zod4, zod4Client } from 'sveltekit-superforms/adapters';
import z from 'zod';
import { apiErrorMessage } from '#lib/api/error.ts';
import {
	createAuthRegistrationStatus,
	createAuthSignUp,
} from '#lib/api/generated/index.ts';
import { AuthSignUpBody } from '#lib/api/generated/neptunaBackend.zod.ts';
import * as Form from '#lib/components/ui/form/index.ts';
import { goto } from '$app/navigation';
import ErrorNotice from '../error-notice.svelte';
import Button from '../ui/button/button.svelte';
import Input from '../ui/input/input.svelte';
import Skeleton from '../ui/skeleton/skeleton.svelte';

let errorMessage = $state('');

const registrationStatus = createAuthRegistrationStatus();

const signUpMutation = createAuthSignUp(() => ({
	mutation: {
		onSuccess: () => goto('/dashboard'),
		onError: (error) => {
			errorMessage = apiErrorMessage(error);
			toast.error(errorMessage);
		},
	},
}));

const AuthSignUpBodyExtended = AuthSignUpBody.extend({
	confirmPassword: z.string(),
}).refine((data) => data.password === data.confirmPassword, {
	message: 'Passwords do not match',
	path: ['confirmPassword'],
});

const form = superForm(defaults(zod4(AuthSignUpBodyExtended)), {
	SPA: true,
	validators: zod4Client(AuthSignUpBodyExtended),
	onUpdate: ({ form }) => {
		if (form.valid) {
			signUpMutation.mutate({ data: form.data });
		}
	},
});

const { form: formData, enhance } = form;
</script>

{#if registrationStatus.isSuccess && !registrationStatus.data.data.open}
	<div class="flex flex-col items-center gap-4 text-center">
		<span class="text-2xl font-bold">Registration is closed</span>
		<p class="text-sm text-balance text-muted-foreground">
			This instance does not accept new sign ups. Ask an administrator to create
			an account for you.
		</p>
		<a
			href="/auth/sign-in"
			class="text-sm underline underline-offset-4 text-muted-foreground hover:text-white transition-colors"
		>
			Back to sign in
		</a>
	</div>
{:else if registrationStatus.isPending}
	<div class="flex flex-col gap-6">
		<Skeleton class="h-14 w-full rounded-lg" />
		<Skeleton class="h-64 w-full rounded-lg" />
	</div>
{:else}
	<form id="sign-up-form" method="POST" use:enhance class="flex flex-col gap-6">
		<div class="flex flex-col items-center gap-1 text-center">
			<span class="text-2xl font-bold">Sign up for your account</span>
			<p class="text-sm text-balance text-muted-foreground">
				Enter your details to create an account
			</p>
		</div>
		<ErrorNotice error={errorMessage} />
		<Form.Field {form} name="username">
			<Form.Control>
				{#snippet children({ props })}
					<Form.Label>Username</Form.Label>
					<Input
						placeholder="admin"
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
					<Form.Label>Password</Form.Label>
					<Input
						type="password"
						placeholder="••••••••"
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
						type="password"
						placeholder="••••••••"
						{...props}
						bind:value={$formData.confirmPassword}
					/>
				{/snippet}
			</Form.Control>
			<Form.FieldErrors />
			<Button type="submit" form="sign-up-form" class="w-full">Sign up</Button>
			<div class="w-full text-center text-muted-foreground text-sm">
				Already have an account?
				<a
					href="/auth/sign-in"
					class="underline underline-offset-4 text-muted-foreground hover:text-white transition-colors"
					>Sign in</a
				>
			</div>
		</Form.Field>
	</form>
{/if}
