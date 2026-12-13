<script lang="ts">
import type { Snippet } from 'svelte';
import { type FormControlProps, FormControlState } from './context.svelte.js';

let {
	children,
}: {
	children?: Snippet<[{ props: FormControlProps }]>;
} = $props();

const id = $props.id();
const control = FormControlState.create(id);
</script>

{@render children?.({ props: control.props })}
