import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { EnvironmentLayout } from '@/components/EnvironmentBanner';
import { formatTitle } from '@/lib/title';

void createInertiaApp({
    serverHead: true,
    layout: () => EnvironmentLayout,
    // Website titles arrive already formatted by the server's `head`; App, Accounts and Admin pages set bare titles.
    title: formatTitle,
    progress: {
        color: '#0d7d6f',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
