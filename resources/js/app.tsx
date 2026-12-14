import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { EnvironmentLayout } from '@/components/EnvironmentBanner';

void createInertiaApp({
    serverHead: true,
    layout: () => EnvironmentLayout,
    // Website titles arrive already formatted by the server (`head`); App, Accounts and Admin pages set bare titles.
    title: (title) => (!title ? 'CareerDocket' : title.includes('CareerDocket') ? title : `${title} · CareerDocket`),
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
