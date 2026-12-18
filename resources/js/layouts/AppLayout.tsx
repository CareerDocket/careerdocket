import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { useState } from 'react';

import { Brand, SkipLink } from '@/components/Brand';
import { LegalLinks } from '@/components/LegalLinks';
import { Toast } from '@/components/Toast';
import { useAppearance } from '@/hooks/useAppearance';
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
    ['Job search preferences', '/preferences'],
] as const;

/** The App's layout: employment-management navigation, with account settings in Accounts. */
export default function AppLayout({ title, children }: { title: string; children: ReactNode }) {
    const { props, url } = usePage<SharedProps>();
    const [open, setOpen] = useState(false);
    const { user } = props.auth;
    const { links } = props;

    useAppearance(props.auth.preferences?.appearance);

    return (
        <>
            <Head title={title} />
            <SkipLink />
            <div className="min-h-screen lg:grid lg:grid-cols-[16rem_1fr] print:block">
                <header className="flex items-center justify-between border-b border-slate-200 bg-white px-4 py-3 lg:hidden dark:border-slate-800 dark:bg-slate-900 print:hidden">
                    <Brand href={links.dashboard ?? links.website} />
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
                        <div className="hidden px-2 lg:block">
                            <Brand href={links.dashboard ?? links.website} />
                        </div>
                        <nav aria-label="Primary">
                            <ul className="flex flex-col gap-0.5">
                                {navigation.map(([label, href]) => {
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
                            <div className="mt-auto flex flex-col gap-1 border-t border-slate-200 pt-4 text-sm dark:border-slate-800">
                                <p className="truncate font-medium">{user.name}</p>
                                <p className="truncate text-slate-600 dark:text-slate-400">{user.email}</p>
                                {links.account && (
                                    <a href={links.account.profile} className="mt-2 underline underline-offset-2">
                                        Account settings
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
                                        className="text-left underline underline-offset-2"
                                    >
                                        Log out
                                    </Link>
                                )}
                            </div>
                        )}
                        <LegalLinks className={user ? '' : 'mt-auto'} />
                    </div>
                </aside>
                <main
                    id="main"
                    tabIndex={-1}
                    className="mx-auto w-full max-w-6xl px-4 py-6 sm:px-6 lg:px-8 print:max-w-none print:p-0"
                >
                    {user && !user.emailVerified && links.verifyEmail && (
                        <p className="mb-4 rounded-md border border-amber-300 bg-amber-50 px-4 py-2 text-sm text-amber-900">
                            Please verify your email address.{' '}
                            <a href={links.verifyEmail} className="underline">
                                Resend the link
                            </a>
                        </p>
                    )}
                    {children}
                </main>
            </div>
            <Toast />
        </>
    );
}
