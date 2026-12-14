import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { EnvironmentLayout } from '@/components/EnvironmentBanner';

void createInertiaApp({
    serverHead: true,
    layout: () => EnvironmentLayout,
    title: (title) => (title ? `${title} · CareerDocket` : 'CareerDocket'),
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
