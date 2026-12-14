<script lang="ts">
import BookIcon from '@lucide/svelte/icons/book';
import HeartIcon from '@lucide/svelte/icons/heart';
import GithubIcon from '#lib/components/icons/github.svelte';
import * as Sidebar from '#lib/components/ui/sidebar/index.ts';
import { links } from '#lib/constants/links.ts';
</script>

<Sidebar.Group class="mt-auto">
	<Sidebar.GroupContent>
		<Sidebar.Menu>
			<Sidebar.MenuItem>
				<Sidebar.MenuButton>
					{#snippet child({ props })}
						<a href={links.docs} target="_blank" {...props}>
							<BookIcon />
							<span>Documentation</span>
						</a>
					{/snippet}
				</Sidebar.MenuButton>
			</Sidebar.MenuItem>
		</Sidebar.Menu>
		<Sidebar.Menu>
			<Sidebar.MenuItem>
				<Sidebar.MenuButton>
					{#snippet child({ props })}
						<a href={links.github} target="_blank" {...props}>
							<GithubIcon />
							<span>GitHub</span>
						</a>
					{/snippet}
				</Sidebar.MenuButton>
			</Sidebar.MenuItem>
		</Sidebar.Menu>
		<Sidebar.Menu>
			<Sidebar.MenuItem>
				<Sidebar.MenuButton>
					{#snippet child({ props })}
						<a href={links.support} target="_blank" {...props}>
							<HeartIcon class="text-red-500!" />
							<span>Support us!</span>
						</a>
					{/snippet}
				</Sidebar.MenuButton>
			</Sidebar.MenuItem>
		</Sidebar.Menu>
	</Sidebar.GroupContent>
</Sidebar.Group>
