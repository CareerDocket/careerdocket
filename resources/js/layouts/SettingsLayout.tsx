import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AppLayout from './AppLayout';

const sections = [
    ['Profile', '/settings/profile'],
    ['Password', '/settings/password'],
    ['Preferences', '/settings/preferences'],
    ['Your data and account', '/settings/account'],
] as const;

export default function SettingsLayout({ title, children }: { title: string; children: ReactNode }) {
    const { url } = usePage();

    return (
        <AppLayout title={title}>
            <h1 className="mb-6 text-2xl font-semibold tracking-tight">Settings</h1>
            <div className="grid gap-6 md:grid-cols-[12rem_1fr]">
                <nav aria-label="Settings">
                    <ul className="flex flex-wrap gap-1 md:flex-col">
                        {sections.map(([label, href]) => (
                            <li key={href}>
                                <Link
                                    href={href}
                                    aria-current={url.startsWith(href) ? 'page' : undefined}
                                    className={`block rounded-md px-3 py-1.5 text-sm ${url.startsWith(href) ? 'bg-slate-200 font-semibold dark:bg-slate-800' : 'hover:bg-slate-100 dark:hover:bg-slate-800'}`}
                                >
                                    {label}
                                </Link>
                            </li>
                        ))}
                    </ul>
                </nav>
                <div className="flex flex-col gap-6">{children}</div>
            </div>
        </AppLayout>
    );
}
