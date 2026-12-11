import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Brand, SkipLink } from '@/components/Brand';
import { Toast } from '@/components/Toast';
import { useAppearance } from '@/hooks/useAppearance';
import type { SharedProps } from '@/types';

/** Platform administration. Visibility here is cosmetic; the server authorizes every request. */
export default function AdminLayout({ title, children }: { title: string; children: ReactNode }) {
    const { props, url } = usePage<SharedProps>();
    const { links } = props;
    useAppearance(props.auth.preferences?.appearance);

    const sections = [
        ['Overview', '/'],
        ['Accounts', '/users'],
    ] as const;

    return (
        <>
            <Head title={title} />
            <SkipLink />
            <header className="border-b border-slate-200 bg-white dark:border-slate-800 dark:bg-slate-900">
                <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-3 px-4 py-3">
                    <Brand href={links.admin ?? links.website} suffix="Administration" />
                    <nav aria-label="Administration" className="flex flex-wrap items-center gap-4 text-sm">
                        {sections.map(([label, href]) => (
                            <Link
                                key={href}
                                href={href}
                                aria-current={url.split('?')[0] === href ? 'page' : undefined}
                                className="underline-offset-2 hover:underline aria-[current=page]:font-semibold"
                            >
                                {label}
                            </Link>
                        ))}
                        {links.dashboard && (
                            <a href={links.dashboard} className="underline underline-offset-2">
                                CareerDocket app
                            </a>
                        )}
                        {links.logout && (
                            <Link
                                href={links.logout}
                                method="post"
                                as="button"
                                className="underline underline-offset-2"
                            >
                                Log out
                            </Link>
                        )}
                    </nav>
                </div>
            </header>
            <main id="main" tabIndex={-1} className="mx-auto max-w-6xl px-4 py-6">
                {children}
            </main>
            <Toast />
        </>
    );
}
