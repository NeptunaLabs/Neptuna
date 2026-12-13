<script lang="ts">
import * as Sidebar from '#lib/components/ui/sidebar/index.ts';
import { sidebarItems } from './items';
</script>

{#each sidebarItems as item}
	<Sidebar.Group>
		<Sidebar.GroupLabel>{item.label}</Sidebar.GroupLabel>
		<Sidebar.GroupContent>
			{#each item.items as subItem}
				<Sidebar.Menu>
					<Sidebar.MenuItem>
						<Sidebar.MenuButton>
							{#snippet child({ props })}
								<a href={subItem.href} {...props}>
									<subItem.icon />
									<span>{subItem.label}</span>
								</a>
							{/snippet}
						</Sidebar.MenuButton>
					</Sidebar.MenuItem>
				</Sidebar.Menu>
			{/each}
		</Sidebar.GroupContent>
	</Sidebar.Group>
{/each}
