import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { primaryButton } from '@/layouts/WebsiteLayout';
import { REPOSITORY } from '@/lib/project';
import type { FaqEntry } from '@/lib/website/faq';
import type { SharedProps } from '@/types';

export const secondaryButton =
    'inline-flex items-center justify-center rounded-md border border-slate-300 bg-white px-4 py-2 text-sm font-semibold text-slate-900 hover:bg-slate-50 dark:border-slate-600 dark:bg-slate-900 dark:text-white dark:hover:bg-slate-800';

/** A full-width band of the page with a heading that names it for assistive technology. */
export function Section({
    id,
    title,
    intro,
    tone = 'plain',
    children,
}: {
    id: string;
    title: string;
    intro?: ReactNode;
    tone?: 'plain' | 'muted';
    children?: ReactNode;
}) {
    const background = tone === 'muted' ? 'bg-slate-50 dark:bg-slate-900' : '';

    return (
        <section aria-labelledby={`${id}-title`} className={background}>
            <div className="mx-auto max-w-6xl px-4 py-16 sm:px-6 sm:py-20">
                <div className="max-w-3xl">
                    <h2 id={`${id}-title`} className="text-2xl font-semibold tracking-tight sm:text-3xl">
                        {title}
                    </h2>
                    {intro && <div className="mt-4 text-lg text-slate-700 dark:text-slate-300">{intro}</div>}
                </div>
                {children && <div className="mt-10">{children}</div>}
            </div>
        </section>
    );
}

/** The opening of an inner page: its single `h1` and a short summary. */
export function PageHero({ eyebrow, title, children }: { eyebrow?: string; title: string; children: ReactNode }) {
    return (
        <div className="border-b border-slate-200 bg-slate-50 dark:border-slate-800 dark:bg-slate-900">
            <div className="mx-auto max-w-6xl px-4 py-14 sm:px-6 sm:py-20">
                {eyebrow && <p className="text-sm font-semibold text-brand-700 dark:text-brand-100">{eyebrow}</p>}
                <h1 className="mt-2 max-w-3xl text-3xl font-semibold tracking-tight sm:text-4xl">{title}</h1>
                <div className="mt-4 max-w-3xl text-lg text-slate-700 dark:text-slate-300">{children}</div>
            </div>
        </div>
    );
}

export interface Feature {
    title: string;
    description: ReactNode;
}

export function FeatureGrid({ features, columns = 3 }: { features: Feature[]; columns?: 2 | 3 }) {
    return (
        <ul className={`grid gap-6 sm:grid-cols-2 ${columns === 3 ? 'lg:grid-cols-3' : ''}`}>
            {features.map((feature) => (
                <li
                    key={feature.title}
                    className="rounded-lg border border-slate-200 bg-white p-6 dark:border-slate-800 dark:bg-slate-950"
                >
                    <h3 className="font-semibold">{feature.title}</h3>
                    <div className="mt-2 text-sm text-slate-700 dark:text-slate-300">{feature.description}</div>
                </li>
            ))}
        </ul>
    );
}

/** A bulleted list with a check mark that is decorative; the text carries the meaning. */
export function CheckList({ items }: { items: ReactNode[] }) {
    return (
        <ul className="space-y-3">
            {items.map((item, index) => (
                <li key={index} className="flex gap-3">
                    <span aria-hidden="true" className="mt-0.5 font-semibold text-brand-700 dark:text-brand-100">
                        ✓
                    </span>
                    <span className="text-slate-700 dark:text-slate-300">{item}</span>
                </li>
            ))}
        </ul>
    );
}

/** A screenshot of the real application, taken with the fictional demonstration account. */
export function Screenshot({
    src,
    alt,
    caption,
    width,
    height,
    eager = false,
}: {
    src: string;
    alt: string;
    caption?: ReactNode;
    width: number;
    height: number;
    eager?: boolean;
}) {
    return (
        <figure>
            <div className="overflow-hidden rounded-lg border border-slate-200 shadow-sm dark:border-slate-700">
                <img
                    src={src}
                    alt={alt}
                    width={width}
                    height={height}
                    loading={eager ? 'eager' : 'lazy'}
                    decoding="async"
                    className="h-auto w-full"
                />
            </div>
            {caption && <figcaption className="mt-3 text-sm text-slate-600 dark:text-slate-400">{caption}</figcaption>}
        </figure>
    );
}

/** Marks functionality as available today or planned, in words rather than color alone. */
export function Availability({ planned = false }: { planned?: boolean }) {
    return planned ? (
        <span className="inline-block rounded-full border border-slate-400 px-2 py-0.5 text-xs font-medium text-slate-700 dark:border-slate-500 dark:text-slate-300">
            Planned, not yet available
        </span>
    ) : (
        <span className="inline-block rounded-full border border-brand-700 px-2 py-0.5 text-xs font-medium text-brand-800 dark:border-brand-100 dark:text-brand-100">
            Available now
        </span>
    );
}

export function Faq({ entries }: { entries: FaqEntry[] }) {
    return (
        <div className="divide-y divide-slate-200 rounded-lg border border-slate-200 dark:divide-slate-800 dark:border-slate-800">
            {entries.map((entry) => (
                <details key={entry.question} className="group p-5">
                    <summary className="flex cursor-pointer items-start justify-between gap-4 font-medium marker:content-none">
                        {entry.question}
                        <span aria-hidden="true" className="text-slate-500 group-open:rotate-45">
                            +
                        </span>
                    </summary>
                    <div className="mt-3 space-y-2 text-slate-700 dark:text-slate-300">
                        {entry.answer.map((paragraph) => (
                            <p key={paragraph}>{paragraph}</p>
                        ))}
                    </div>
                </details>
            ))}
        </div>
    );
}

/** The closing invitation shared by every page. */
export function CallToAction({ title = 'Start tracking your job search today' }: { title?: string }) {
    const { links, auth } = usePage<SharedProps>().props;

    return (
        <section aria-labelledby="cta-title" className="bg-slate-900 text-white dark:bg-slate-900">
            <div className="mx-auto max-w-6xl px-4 py-16 text-center sm:px-6">
                <h2 id="cta-title" className="text-2xl font-semibold tracking-tight sm:text-3xl">
                    {title}
                </h2>
                <p className="mx-auto mt-4 max-w-2xl text-slate-300">
                    Free for every job seeker, with no premium tier. Your records stay yours to export or delete at any
                    time.
                </p>
                <div className="mt-8 flex flex-wrap justify-center gap-3">
                    {auth.user ? (
                        <a href={links.openApp} className={primaryButton}>
                            Open CareerDocket
                        </a>
                    ) : (
                        <a href={links.register} className={primaryButton}>
                            Create a free account
                        </a>
                    )}
                    <a
                        href={REPOSITORY}
                        className="inline-flex items-center justify-center rounded-md border border-slate-500 px-4 py-2 text-sm font-semibold text-white hover:bg-slate-800"
                    >
                        View the source on GitHub
                    </a>
                </div>
            </div>
        </section>
    );
}

export function InlineLink({ href, children }: { href: string; children: ReactNode }) {
    const className =
        'font-medium text-brand-700 underline underline-offset-2 hover:text-brand-800 dark:text-brand-100';

    return href.startsWith('/') ? (
        <Link href={href} className={className}>
            {children}
        </Link>
    ) : (
        <a href={href} className={className}>
            {children}
        </a>
    );
}
