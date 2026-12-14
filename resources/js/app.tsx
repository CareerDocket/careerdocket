import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { EnvironmentLayout } from '@/components/EnvironmentBanner';
import { formatTitle } from '@/lib/title';

void createInertiaApp({
    serverHead: true,
    layout: () => EnvironmentLayout,
    // The application's name comes from APP_NAME (the shared `name` prop). Website titles arrive already formatted by the
    // server's `head`; App, Accounts and Admin pages set bare titles.
    title: (title, page) => formatTitle(title, typeof page.props.name === 'string' ? page.props.name : ''),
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
