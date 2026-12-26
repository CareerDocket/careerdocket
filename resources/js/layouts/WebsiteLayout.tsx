import { Link, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useId, useRef, useState } from 'react';

import { Brand, SkipLink } from '@/components/Brand';
import { ISSUES, REPOSITORY, repositoryFile } from '@/lib/project';
import { useAppearance } from '@/hooks/useAppearance';
import type { SharedProps } from '@/types';

const navigation = [
    { href: '/features', label: 'Features' },
    { href: '/job-seekers', label: 'Job seekers' },
    { href: '/employment-assistance', label: 'Employment assistance' },
    { href: '/open-source', label: 'Open source' },
    { href: '/about', label: 'About' },
];

const footer: { heading: string; links: { href: string; label: string; external?: boolean }[] }[] = [
    {
        heading: 'Product',
        links: [
            { href: '/features', label: 'Features' },
            { href: '/job-seekers', label: 'For job seekers' },
            { href: '/employment-assistance', label: 'Employment assistance' },
            { href: '/roadmap', label: 'Roadmap' },
            { href: '/faq', label: 'FAQ' },
        ],
    },
    {
        heading: 'Project',
        links: [
            { href: '/about', label: 'About' },
            { href: '/open-source', label: 'Free and open source' },
            { href: '/community', label: 'Community' },
            { href: '/support', label: 'Support' },
        ],
    },
    {
        heading: 'Resources',
        links: [
            { href: REPOSITORY, label: 'Source code on GitHub', external: true },
            { href: repositoryFile('CONTRIBUTING.md'), label: 'Contributing', external: true },
            { href: repositoryFile('GOVERNANCE.md'), label: 'Governance', external: true },
            { href: repositoryFile('SECURITY.md'), label: 'Security policy', external: true },
            { href: ISSUES, label: 'Issues', external: true },
        ],
    },
    {
        heading: 'Legal',
        links: [
            { href: '/privacy', label: 'Privacy Policy' },
            { href: '/terms', label: 'Terms of Service' },
            { href: '/security', label: 'Security' },
        ],
    },
];

const navLink =
    'rounded-md px-3 py-2 text-sm font-medium text-slate-700 hover:bg-slate-100 hover:text-slate-900 dark:text-slate-300 dark:hover:bg-slate-800 dark:hover:text-white';

/** The public website's header, navigation and footer. Sign-in and registration live on Accounts (full page loads). */
export default function WebsiteLayout({ children }: { children: ReactNode }) {
    const { props, url } = usePage<SharedProps>();
    const { links, auth } = props;
    const signedIn = auth.user !== null;
    const [open, setOpen] = useState(false);
    const menuId = useId();
    const menuButton = useRef<HTMLButtonElement>(null);
    useAppearance(auth.preferences?.appearance);

    useEffect(() => {
        if (!open) {
            return;
        }
        const close = (event: KeyboardEvent) => {
            if (event.key !== 'Escape') {
                return;
            }
            // Focus would otherwise be lost on a link that is about to be hidden.
            if (document.getElementById(menuId)?.contains(document.activeElement)) {
                menuButton.current?.focus();
            }
            setOpen(false);
        };
        window.addEventListener('keydown', close);
        return () => window.removeEventListener('keydown', close);
    }, [open, menuId]);

    const current = (href: string) => (url.split('?')[0] === href ? 'page' : undefined);

    const accountActions = signedIn ? (
        <a href={links.openApp} className={primaryButton}>
            Open CareerDocket
        </a>
    ) : (
        <>
            <a href={links.login} className={navLink}>
                Sign in
            </a>
            <a href={links.register} className={primaryButton}>
                Create a free account
            </a>
        </>
    );

    return (
        <div className="flex min-h-screen flex-col bg-white text-slate-900 dark:bg-slate-950 dark:text-slate-100">
            <SkipLink />
            <header className="border-b border-slate-200 dark:border-slate-800">
                <div className="mx-auto flex max-w-6xl items-center justify-between gap-4 px-4 py-4 sm:px-6">
                    <Brand href="/" sameProduct />
                    <nav aria-label="Main" className="hidden lg:block">
                        <ul className="flex items-center gap-1">
                            {navigation.map((item) => (
                                <li key={item.href}>
                                    <Link
                                        href={item.href}
                                        aria-current={current(item.href)}
                                        className={`${navLink} aria-[current=page]:text-brand-700 dark:aria-[current=page]:text-brand-100`}
                                    >
                                        {item.label}
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    </nav>
                    <div className="hidden items-center gap-2 lg:flex">{accountActions}</div>
                    <button
                        ref={menuButton}
                        type="button"
                        className="rounded-md border border-slate-300 px-3 py-2 text-sm font-medium lg:hidden dark:border-slate-700"
                        aria-expanded={open}
                        aria-controls={menuId}
                        onClick={() => setOpen(!open)}
                    >
                        {open ? 'Close menu' : 'Menu'}
                    </button>
                </div>
                <div
                    id={menuId}
                    hidden={!open}
                    className="border-t border-slate-200 px-4 pb-4 lg:hidden dark:border-slate-800"
                >
                    <nav aria-label="Main">
                        <ul className="flex flex-col gap-1 pt-3">
                            {navigation.map((item) => (
                                <li key={item.href}>
                                    <Link
                                        href={item.href}
                                        aria-current={current(item.href)}
                                        className={`block ${navLink}`}
                                    >
                                        {item.label}
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    </nav>
                    <div className="mt-3 flex flex-wrap items-center gap-2">{accountActions}</div>
                </div>
            </header>

            <main id="main" tabIndex={-1} className="flex-1 focus:outline-none">
                {children}
            </main>

            <footer className="border-t border-slate-200 bg-slate-50 dark:border-slate-800 dark:bg-slate-900">
                <div className="mx-auto grid max-w-6xl gap-10 px-4 py-12 sm:px-6 md:grid-cols-3 lg:grid-cols-5">
                    <div className="space-y-3">
                        <Brand href="/" sameProduct />
                        <p className="text-sm text-slate-600 dark:text-slate-400">
                            Free, open-source and privacy-first job search tracking. MIT licensed.
                        </p>
                        {links.donate && (
                            <a
                                href={links.donate}
                                className="inline-block text-sm font-medium underline underline-offset-2"
                            >
                                Donate to support CareerDocket
                            </a>
                        )}
                    </div>
                    {footer.map((group) => (
                        <nav key={group.heading} aria-label={group.heading}>
                            <h2 className="text-sm font-semibold">{group.heading}</h2>
                            <ul className="mt-3 space-y-2 text-sm">
                                {group.links.map((item) => (
                                    <li key={item.href}>
                                        {item.external ? (
                                            <a href={item.href} className={footerLink}>
                                                {item.label}
                                            </a>
                                        ) : (
                                            <Link href={item.href} className={footerLink}>
                                                {item.label}
                                            </Link>
                                        )}
                                    </li>
                                ))}
                            </ul>
                        </nav>
                    ))}
                </div>
                <div className="border-t border-slate-200 dark:border-slate-800">
                    <p className="mx-auto max-w-6xl px-4 py-6 text-xs text-slate-600 sm:px-6 dark:text-slate-400">
                        CareerDocket is community software, not a government service, and isn't affiliated with or
                        endorsed by any employment agency.
                    </p>
                </div>
            </footer>
        </div>
    );
}

export const primaryButton =
    'inline-flex items-center justify-center rounded-md bg-brand-700 px-4 py-2 text-sm font-semibold text-white hover:bg-brand-800';

const footerLink =
    'text-slate-700 underline-offset-2 hover:text-slate-900 hover:underline dark:text-slate-300 dark:hover:text-white';
