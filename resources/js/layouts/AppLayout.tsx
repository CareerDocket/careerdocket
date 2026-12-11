import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { useEffect, useState } from 'react';

import type { SharedProps } from '@/types';

const navigation = [
    ['Dashboard', '/dashboard'],
    ['Campaigns', '/campaigns'],
    ['Applications', '/applications'],
    ['Opportunities', '/opportunities'],
    ['Employers', '/employers'],
    ['Interviews', '/interviews'],
    ['Employment assistance', '/assistance-providers'],
    ['Referrals', '/referrals'],
    ['Employment barriers', '/barriers'],
    ['Reminders', '/reminders'],
    ['Reports', '/reports'],
    ['Settings', '/settings/profile'],
] as const;

export function useAppearance(appearance: string | undefined) {
    useEffect(() => {
        const media = window.matchMedia('(prefers-color-scheme: dark)');
        const apply = () => {
            const dark = appearance === 'dark' || (appearance !== 'light' && media.matches);
            document.documentElement.classList.toggle('dark', dark);
        };
        apply();
        media.addEventListener('change', apply);
        return () => media.removeEventListener('change', apply);
    }, [appearance]);
}

export function Toast() {
    const page = usePage<SharedProps>();
    const toast = (page.flash as Record<string, unknown> | undefined)?.toast;
    const message = typeof toast === 'string' ? toast : page.props.status;

    return (
        <div role="status" aria-live="polite" className="fixed right-4 bottom-4 z-50 max-w-sm">
            {message && (
                <p className="rounded-md bg-slate-900 px-4 py-3 text-sm text-white shadow-lg dark:bg-white dark:text-slate-900">
                    {message}
                </p>
            )}
        </div>
    );
}

export default function AppLayout({ title, children }: { title: string; children: ReactNode }) {
    const { props, url } = usePage<SharedProps>();
    const [open, setOpen] = useState(false);
    const user = props.auth.user;

    useAppearance(props.auth.preferences?.appearance);

    const links = user?.isAdministrator ? [...navigation, ['Administration', '/admin'] as const] : navigation;

    return (
        <>
            <Head title={title} />
            <a
                href="#main"
                className="sr-only z-50 rounded bg-white px-3 py-2 text-slate-900 focus:not-sr-only focus:fixed focus:top-2 focus:left-2"
            >
                Skip to main content
            </a>
            <div className="min-h-screen lg:grid lg:grid-cols-[16rem_1fr] print:block">
                <header className="flex items-center justify-between border-b border-slate-200 bg-white px-4 py-3 lg:hidden dark:border-slate-800 dark:bg-slate-900 print:hidden">
                    <Link href="/dashboard" className="font-semibold">
                        CareerDocket
                    </Link>
                    <button
                        type="button"
                        className="rounded-md border border-slate-300 px-3 py-1.5 text-sm dark:border-slate-600"
                        aria-expanded={open}
                        aria-controls="primary-navigation"
                        onClick={() => setOpen(!open)}
                    >
                        Menu
                    </button>
                </header>
                <aside
                    id="primary-navigation"
                    className={`${open ? 'block' : 'hidden'} border-r border-slate-200 bg-white lg:block dark:border-slate-800 dark:bg-slate-900 print:hidden`}
                >
                    <div className="sticky top-0 flex max-h-screen flex-col gap-6 overflow-y-auto p-4">
                        <Link href="/dashboard" className="hidden px-2 text-lg font-semibold tracking-tight lg:block">
                            Career<span className="text-brand-700 dark:text-brand-100">Docket</span>
                        </Link>
                        <nav aria-label="Primary">
                            <ul className="flex flex-col gap-0.5">
                                {links.map(([label, href]) => {
                                    const current =
                                        url === href || url.startsWith(`${href}/`) || url.startsWith(`${href}?`);
                                    return (
                                        <li key={href}>
                                            <Link
                                                href={href}
                                                aria-current={current ? 'page' : undefined}
                                                className={`block rounded-md px-2 py-1.5 text-sm ${current ? 'bg-brand-50 font-semibold text-brand-800 dark:bg-slate-800 dark:text-brand-100' : 'text-slate-700 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800'}`}
                                            >
                                                {label}
                                            </Link>
                                        </li>
                                    );
                                })}
                            </ul>
                        </nav>
                        {user && (
                            <div className="mt-auto border-t border-slate-200 pt-4 text-sm dark:border-slate-800">
                                <p className="truncate font-medium">{user.name}</p>
                                <p className="truncate text-slate-600 dark:text-slate-400">{user.email}</p>
                                <Link
                                    href="/logout"
                                    method="post"
                                    as="button"
                                    className="mt-2 text-sm underline underline-offset-2"
                                >
                                    Log out
                                </Link>
                            </div>
                        )}
                    </div>
                </aside>
                <main
                    id="main"
                    tabIndex={-1}
                    className="mx-auto w-full max-w-6xl px-4 py-6 sm:px-6 lg:px-8 print:max-w-none print:p-0"
                >
                    {user && !user.emailVerified && (
                        <p className="mb-4 rounded-md border border-amber-300 bg-amber-50 px-4 py-2 text-sm text-amber-900">
                            Please verify your email address.{' '}
                            <Link href="/verify-email" className="underline">
                                Resend the link
                            </Link>
                        </p>
                    )}
                    {children}
                </main>
            </div>
            <Toast />
        </>
    );
}
