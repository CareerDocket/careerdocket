import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { EnvironmentLayout } from '@/components/EnvironmentBanner';

void createInertiaApp({
    serverHead: true,
    layout: () => EnvironmentLayout,
    // The application's name comes from APP_NAME (the shared `name` prop). Website titles arrive already formatted by the
    // server's `head`; App, Accounts and Admin pages set bare titles.
    title: (title, page) => {
        const name = typeof page.props.name === 'string' ? page.props.name : '';
        if (!name || !title || title === name) {
            return title || name;
        }
        return title.endsWith(` · ${name}`) ? title : `${title} · ${name}`;
    },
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
