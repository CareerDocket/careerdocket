import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Brand, SkipLink } from '@/components/Brand';
import { LegalLinks } from '@/components/LegalLinks';
import { Toast } from '@/components/Toast';
import { useAppearance } from '@/hooks/useAppearance';
import type { SharedProps } from '@/types';

/** Account settings shared by every product, without the App's employment navigation. */
export default function AccountsLayout({ title, children }: { title: string; children: ReactNode }) {
    const { props, url } = usePage<SharedProps>();
    const { links } = props;
    useAppearance(props.auth.preferences?.appearance);

    const sections = links.account
        ? ([
              ['Profile', links.account.profile],
              ['Password', links.account.password],
              ['Preferences', links.account.preferences],
              ['Your data and account', links.account.data],
          ] as const)
        : [];

    return (
        <>
            <Head title={title} />
            <SkipLink />
            <header className="border-b border-slate-200 bg-white dark:border-slate-800 dark:bg-slate-900 print:hidden">
                <div className="mx-auto flex max-w-5xl flex-wrap items-center justify-between gap-3 px-4 py-3">
                    <Brand href={links.website} suffix="Account" />
                    <nav aria-label="Products" className="flex flex-wrap items-center gap-4 text-sm">
                        {links.dashboard && (
                            <a href={links.dashboard} className="underline underline-offset-2">
                                Back to CareerDocket
                            </a>
                        )}
                        {links.admin && (
                            <a href={links.admin} className="underline underline-offset-2">
                                Administration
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
            <main id="main" tabIndex={-1} className="mx-auto max-w-5xl px-4 py-6">
                <h1 className="mb-6 text-2xl font-semibold tracking-tight">Your CareerDocket account</h1>
                <div className="grid gap-6 md:grid-cols-[12rem_1fr]">
                    <nav aria-label="Account settings">
                        <ul className="flex flex-wrap gap-1 md:flex-col">
                            {sections.map(([label, href]) => {
                                const current = href.endsWith(url.split('?')[0]);
                                return (
                                    <li key={href}>
                                        <Link
                                            href={href}
                                            aria-current={current ? 'page' : undefined}
                                            className={`block rounded-md px-3 py-1.5 text-sm ${current ? 'bg-slate-200 font-semibold dark:bg-slate-800' : 'hover:bg-slate-100 dark:hover:bg-slate-800'}`}
                                        >
                                            {label}
                                        </Link>
                                    </li>
                                );
                            })}
                        </ul>
                    </nav>
                    <div className="flex flex-col gap-6">{children}</div>
                </div>
            </main>
            <footer className="mx-auto max-w-5xl border-t border-slate-200 px-4 py-6 dark:border-slate-800 print:hidden">
                <LegalLinks />
            </footer>
            <Toast />
        </>
    );
}
