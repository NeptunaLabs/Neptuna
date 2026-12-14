<script lang="ts">
import SignInForm from '#lib/components/auth/sign-in-form.svelte';
import Favicon from '#lib/components/favicon.svelte';
import DiscordIcon from '#lib/components/icons/discord.svelte';
import GithubIcon from '#lib/components/icons/github.svelte';
import XIcon from '#lib/components/icons/x.svelte';
import { links } from '#lib/constants/links.ts';
</script>

<div class="flex flex-col w-full h-full gap-4 p-6 md:p-10 overflow-hidden">
	<div class="flex justify-center gap-2 md:justify-start">
		<a href={links.website} class="flex items-center gap-2">
			<div class="flex items-center justify-center size-8 rounded-md bg-white">
				<Favicon class="size-6 text-black" />
			</div>
			<span class="text-lg font-semibold">Neptuna</span>
		</a>
	</div>
	<div class="flex flex-1 items-center justify-center">
		<div class="w-full max-w-sm">
			<SignInForm />
		</div>
	</div>
	<div class="flex justify-center gap-2 md:justify-start">
		<a
			href={links.github}
			target="_blank"
			class="flex items-center justify-center size-8 rounded-md bg-white"
		>
			<GithubIcon class="size-6 text-black" />
		</a>
		<a
			href={links.discord}
			target="_blank"
			class="flex items-center justify-center size-8 rounded-md bg-white"
		>
			<DiscordIcon class="size-6 text-black" />
		</a>
		<a
			href={links.twitter}
			target="_blank"
			class="flex items-center justify-center size-8 rounded-md bg-white"
		>
			<XIcon class="size-6 text-black" />
		</a>
	</div>
</div>
