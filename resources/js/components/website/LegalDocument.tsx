import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import WebsiteLayout from '@/layouts/WebsiteLayout';
import { formatDate } from '@/lib/format';
import { effectiveDateLabel, isTestingDeployment } from '@/lib/legal';
import type { LegalDocument as Document, SharedProps } from '@/types';

export interface LegalSection {
    /** The fragment the table of contents links to; stable, so shared links keep working between versions. */
    id: string;
    title: string;
    body: ReactNode;
}

const prose =
    'space-y-4 leading-7 text-slate-700 dark:text-slate-300 [&_a]:font-medium [&_a]:text-brand-700 [&_a]:underline [&_a]:underline-offset-2 dark:[&_a]:text-brand-100 [&_h3]:mt-6 [&_h3]:font-semibold [&_h3]:text-slate-900 dark:[&_h3]:text-white [&_li]:mt-1 [&_ol]:list-decimal [&_ol]:pl-6 [&_strong]:text-slate-900 dark:[&_strong]:text-white [&_ul]:list-disc [&_ul]:pl-6';

/**
 * A public legal document: its version and dates, a table of contents and numbered sections. The metadata comes from
 * the server (`src/legal.rs`), which also decides what users accept.
 */
export function LegalDocument({
    document,
    summary,
    sections,
}: {
    document: Document;
    summary: ReactNode;
    sections: LegalSection[];
}) {
    const { environment } = usePage<SharedProps>().props;

    return (
        <WebsiteLayout>
            <div className="border-b border-slate-200 bg-slate-50 dark:border-slate-800 dark:bg-slate-900">
                <div className="mx-auto max-w-6xl px-4 py-12 sm:px-6 sm:py-16">
                    <p className="text-sm font-semibold text-brand-700 dark:text-brand-100">Legal</p>
                    <h1 className="mt-2 text-3xl font-semibold tracking-tight sm:text-4xl">{document.title}</h1>
                    <div className="mt-4 max-w-3xl text-lg text-slate-700 dark:text-slate-300">{summary}</div>
                    <dl className="mt-6 grid max-w-3xl grid-cols-2 gap-x-6 gap-y-3 text-sm sm:grid-cols-4">
                        <Meta label="Version" value={document.version} />
                        <Meta label="Status" value={document.status === 'draft' ? 'Draft for review' : 'Approved'} />
                        <Meta label="Effective date" value={effectiveDateLabel(document)} />
                        <Meta label="Last updated" value={formatDate(document.updated_on)} />
                    </dl>
                </div>
            </div>

            <div className="mx-auto max-w-6xl px-4 py-10 sm:px-6">
                <div className="max-w-3xl space-y-4">
                    {document.status === 'draft' && (
                        <Notice title="Draft for review">
                            This document is a draft prepared for maintainer review and, where needed, legal review. It
                            has not been approved, has not been reviewed by a lawyer, and is not yet in effect. Text in
                            square brackets marks information the operator still has to provide.
                        </Notice>
                    )}
                    {isTestingDeployment(environment) && (
                        <Notice title="This is a testing environment">
                            <ul className="list-disc space-y-1 pl-5">
                                <li>This site is for testing CareerDocket, not the production service.</li>
                                <li>Enter fictional employment records only.</li>
                                <li>Records may be reset or deleted at any time without notice.</li>
                                <li>The production service’s availability and retention commitments don’t apply.</li>
                                <li>Don’t upload or enter confidential employment information.</li>
                            </ul>
                        </Notice>
                    )}
                </div>

                <div className="mt-10 gap-12 lg:grid lg:grid-cols-[15rem_1fr]">
                    <nav aria-labelledby="contents-title" className="mb-10 lg:mb-0">
                        <div className="lg:sticky lg:top-6">
                            <h2 id="contents-title" className="text-sm font-semibold">
                                Contents
                            </h2>
                            <ol className="mt-3 space-y-1.5 text-sm">
                                {sections.map((section, index) => (
                                    <li key={section.id}>
                                        <a
                                            href={`#${section.id}`}
                                            className="text-slate-700 underline-offset-2 hover:text-slate-900 hover:underline dark:text-slate-300 dark:hover:text-white"
                                        >
                                            {index + 1}. {section.title}
                                        </a>
                                    </li>
                                ))}
                            </ol>
                        </div>
                    </nav>

                    <div className="max-w-3xl space-y-12">
                        {sections.map((section, index) => (
                            <section key={section.id} aria-labelledby={section.id} className="scroll-mt-6">
                                <h2
                                    id={section.id}
                                    tabIndex={-1}
                                    className="scroll-mt-6 text-xl font-semibold tracking-tight focus:outline-none sm:text-2xl"
                                >
                                    {index + 1}. {section.title}
                                </h2>
                                <div className={`mt-4 ${prose}`}>{section.body}</div>
                                <p className="mt-4 text-sm">
                                    <a href="#contents-title" className="text-slate-600 underline dark:text-slate-400">
                                        Back to contents
                                    </a>
                                </p>
                            </section>
                        ))}
                    </div>
                </div>
            </div>
        </WebsiteLayout>
    );
}

function Meta({ label, value }: { label: string; value: string }) {
    return (
        <div>
            <dt className="text-slate-600 dark:text-slate-400">{label}</dt>
            <dd className="font-medium">{value}</dd>
        </div>
    );
}

/** A notice whose heading says what it is, so it never depends on its color. */
function Notice({ title, children }: { title: string; children: ReactNode }) {
    return (
        <aside
            aria-label={title}
            className="rounded-md border-l-4 border-amber-500 bg-amber-50 px-4 py-3 text-sm text-amber-950 dark:border-amber-400 dark:bg-amber-950 dark:text-amber-50"
        >
            <p className="font-semibold">{title}</p>
            <div className="mt-1">{children}</div>
        </aside>
    );
}

/** The operator as configured, or a plain statement that it hasn't been provided. Never guessed. */
export function OperatorDetails() {
    const { operator } = usePage<SharedProps>().props.legal;

    return (
        <dl className="grid gap-2 sm:grid-cols-[10rem_1fr]">
            <dt className="font-semibold">Operator</dt>
            <dd>
                {operator.name ??
                    '[Not yet provided: the legal name of the person or organization operating this service]'}
            </dd>
            <dt className="font-semibold">Privacy and legal contact</dt>
            <dd>
                {operator.contact ? (
                    <a href={operator.contact}>{operator.contact.replace(/^mailto:/, '')}</a>
                ) : (
                    '[Not yet provided: a contact address for privacy and legal questions]'
                )}
            </dd>
        </dl>
    );
}
