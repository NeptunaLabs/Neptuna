import { defineConfig } from 'orval';

export default defineConfig({
    api: {
        output: {
            mode: 'tags-split',
            target: 'src/lib/api/generated',
            schemas: 'src/lib/api/generated/schemas',
            client: 'svelte-query',
            clean: true,
            override: {
                fetch: {
                    useRuntimeFetcher: true,
                    forceSuccessResponse: true,
                },
                query: {
                    useInvalidate: true,
                },
            },
        },
        input: {
            target: './src/lib/api/openapi.json',
        },
    },
    apiZod: {
        input: {
            target: './src/lib/api/openapi.json',
        },
        output: {
            client: 'zod',
            target: 'src/lib/api/generated',
            fileExtension: '.zod.ts',
        },
    },
});
