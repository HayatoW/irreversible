import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig(({ isSsrBuild }) => ({
    lint: {
        ignorePatterns: ['.agents/**', 'public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
        jsPlugins: ['@shadcn/lint'],
        rules: {
            'shadcn/no-restyle': ['error', { allow: ['layout'] }],
            'shadcn/no-raw-colors': 'error',
            'shadcn/no-arbitrary-values': ['error', { allow: ['layout'] }],
            'shadcn/no-inline-styles': 'error',
            'shadcn/require-static-classes': 'error',
        },
        overrides: [
            {
                files: ['resources/js/components/ui/**'],
                rules: {
                    'shadcn/no-restyle': 'off',
                    'shadcn/no-arbitrary-values': 'off',
                    'shadcn/require-static-classes': 'off',
                },
            },
        ],
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['.agents/**', '**/*.md', 'resources/views/**', 'skills-lock.json'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.tsx',
            refresh: ['resources/views/**'],
            detectTls: false,
        }),
        inertia(),
        react(),
        tailwindcss(),
    ]),
    ssr: isSsrBuild ? { noExternal: true } : undefined,
    server: {
        host: 'localhost',
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
}));
