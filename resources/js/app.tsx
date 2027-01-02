import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { ThemeProvider } from '@/components/theme-provider';
import SiteLayout from '@/layouts/site-layout';

void createInertiaApp({
    serverHead: true,
    layout: () => SiteLayout,
    withApp: (app) => <ThemeProvider>{app}</ThemeProvider>,
    progress: {
        color: 'var(--primary)',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
