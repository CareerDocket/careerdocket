import { Link, usePage } from '@inertiajs/react';

import {
    CallToAction,
    CheckList,
    Faq,
    FeatureGrid,
    InlineLink,
    Screenshot,
    Section,
    secondaryButton,
} from '@/components/website/blocks';
import WebsiteLayout, { primaryButton } from '@/layouts/WebsiteLayout';
import { REPOSITORY, repositoryFile } from '@/lib/project';
import { faq } from '@/lib/website/faq';
import { screenshots } from '@/lib/website/screenshots';
import type { SharedProps } from '@/types';

const coreFeatures = [
    {
        title: 'Applications and status history',
        description:
            'Record every application with its employer, position and submission date. Each status change is kept in a dated history, so you can always see how an application progressed.',
    },
    {
        title: 'Job search campaigns',
        description:
            'Group your search into campaigns, such as a career change or a seasonal search, and see each one’s activity on its own.',
    },
    {
        title: 'Employers, contacts and opportunities',
        description:
            'Keep employers, the people you spoke with and the openings you found together, including openings you decided not to pursue and why.',
    },
    {
        title: 'Interviews and reminders',
        description:
            'Schedule interviews, add them to your calendar and set follow-up reminders, with optional reminder emails.',
    },
    {
        title: 'Reports and exports',
        description:
            'Produce printable employment search reports for any period, and export your applications as CSV or Excel files.',
    },
    {
        title: 'Your data, your control',
        description:
            'Download everything as JSON or delete your account and all of your employment records at any time.',
    },
];

export default function Home() {
    const { links, auth } = usePage<SharedProps>().props;

    return (
        <WebsiteLayout>
            {/* 2. Hero */}
            <section aria-labelledby="hero-title" className="border-b border-slate-200 dark:border-slate-800">
                <div className="mx-auto grid max-w-6xl items-center gap-12 px-4 py-16 sm:px-6 sm:py-24 lg:grid-cols-2">
                    <div>
                        <p className="text-sm font-semibold text-brand-700 dark:text-brand-100">
                            Free and open-source job search tracking
                        </p>
                        <h1 id="hero-title" className="mt-3 text-4xl font-semibold tracking-tight sm:text-5xl">
                            Every application. Every response. Every opportunity.
                        </h1>
                        <p className="mt-6 text-lg text-slate-700 dark:text-slate-300">
                            CareerDocket is an accessible, privacy-first place to manage your job search. Record your
                            applications and employer communications, see which employers actually respond, document the
                            barriers you meet, and produce clear reports for yourself or the people helping you.
                        </p>
                        <div className="mt-8 flex flex-wrap gap-3">
                            {auth.user ? (
                                <a href={links.openApp} className={primaryButton}>
                                    Open CareerDocket
                                </a>
                            ) : (
                                <a href={links.register} className={primaryButton}>
                                    Create a free account
                                </a>
                            )}
                            <a href={REPOSITORY} className={secondaryButton}>
                                View on GitHub
                            </a>
                        </div>
                        <p className="mt-4 text-sm text-slate-600 dark:text-slate-400">
                            No premium tier. No advertising. MIT licensed.
                        </p>
                    </div>
                    {/* 3. Application preview */}
                    <Screenshot
                        {...screenshots.dashboard}
                        eager
                        caption="The dashboard of the fictional demonstration account."
                    />
                </div>
            </section>

            {/* 4. Core features */}
            <Section
                id="features"
                title="Everything your job search produces, in one place"
                intro={
                    <p>
                        Spreadsheets and inboxes lose the details. CareerDocket keeps the whole record, from the first
                        opening you notice to the final outcome.{' '}
                        <InlineLink href="/features">See every feature</InlineLink>.
                    </p>
                }
            >
                <FeatureGrid features={coreFeatures} />
            </Section>

            {/* 5. Employer responsiveness */}
            <Section
                id="responsiveness"
                tone="muted"
                title="See which employers actually respond"
                intro={
                    <p>
                        An automatic “we received your application” email isn’t a response from a person. CareerDocket
                        records automated acknowledgments separately from human replies, so your response rates reflect
                        real contact.
                    </p>
                }
            >
                <div className="grid gap-10 lg:grid-cols-2">
                    <CheckList
                        items={[
                            'Response rates divide by the applications you actually submitted, and always show that count.',
                            'Each message is classified as a human response, an automated acknowledgment, unclassified or not a response. Unclassified messages don’t count toward any response rate.',
                            'Silence is recorded as no response yet. It is never treated as a rejection or a judgment about you.',
                            <>
                                The calculations are documented in the open:{' '}
                                <InlineLink href={repositoryFile('docs/analytics.md')}>
                                    analytics methodology
                                </InlineLink>
                                .
                            </>,
                        ]}
                    />
                    <Screenshot
                        {...screenshots.applications}
                        caption="Applications from the fictional demonstration account, with statuses written out in words."
                    />
                </div>
            </Section>

            {/* 6. Barriers and referrals */}
            <Section
                id="barriers"
                title="Document barriers and referrals, not just applications"
                intro={
                    <p>
                        Some openings aren’t a fit through no fault of your own: a driving requirement without a
                        vehicle, a certification you don’t hold yet, or a schedule you can’t work. CareerDocket keeps
                        that record instead of losing it.
                    </p>
                }
            >
                <div className="grid gap-10 lg:grid-cols-2">
                    <Screenshot
                        {...screenshots.barriers}
                        caption="Employment barriers recorded by the fictional demonstration account."
                    />
                    <CheckList
                        items={[
                            'Record barriers such as transportation, licensing, experience or schedule requirements, describing circumstances rather than diagnoses.',
                            'Note why you decided not to pursue an opportunity.',
                            'Track referrals from counselors, career centers and other assistance providers, including referrals that weren’t suitable.',
                            'See how many referrals led to applications and interviews.',
                        ]}
                    />
                </div>
            </Section>

            {/* 7. Reporting */}
            <Section
                id="reporting"
                tone="muted"
                title="Clear employment search reports"
                intro={
                    <p>
                        Choose a period and CareerDocket summarizes your applications, employer responses, interviews,
                        referrals and barriers. Print it or save it as a PDF from your browser.
                    </p>
                }
            >
                <div className="grid gap-10 lg:grid-cols-2">
                    <CheckList
                        items={[
                            'Notes are left out unless you choose to include them, and names can be redacted.',
                            'Reports are generated by you from your own records. They are not official government forms.',
                            'Export applications as CSV or Excel files whenever you need them.',
                        ]}
                    />
                    <Screenshot
                        {...screenshots.report}
                        caption="A report for the fictional demonstration account. All names and numbers are invented."
                    />
                </div>
            </Section>

            {/* 8. Who it helps */}
            <Section id="audience" title="Who CareerDocket helps">
                <FeatureGrid
                    features={[
                        {
                            title: 'Job seekers',
                            description: (
                                <>
                                    Anyone looking for work who wants an organized, honest record of their search.{' '}
                                    <InlineLink href="/job-seekers">For job seekers</InlineLink>
                                </>
                            ),
                        },
                        {
                            title: 'People working with employment services',
                            description: (
                                <>
                                    Job seekers who report their activity to a counselor, career center or workforce
                                    program can share reports they create themselves.{' '}
                                    <InlineLink href="/employment-assistance">Employment assistance</InlineLink>
                                </>
                            ),
                        },
                        {
                            title: 'Counselors and coaches',
                            description:
                                'Reports a job seeker chooses to share give a clear view of applications, responses, referrals and barriers. Counselors don’t need an account.',
                        },
                    ]}
                />
            </Section>

            {/* 9. Free and open source */}
            <Section
                id="free"
                tone="muted"
                title="Free for job seekers. Open source for everyone."
                intro={<p>CareerDocket isn’t a commercial product with a free trial. It is community software.</p>}
            >
                <div className="grid gap-10 lg:grid-cols-2">
                    <CheckList
                        items={[
                            'Every job seeker feature is free. There are no premium job seeker features.',
                            'Donations are voluntary and never unlock anything.',
                            'CareerDocket does not sell personal employment information.',
                        ]}
                    />
                    <CheckList
                        items={[
                            'The source code is MIT licensed and public on GitHub.',
                            'You can host your own copy with Docker.',
                            <>
                                <InlineLink href="/open-source">Read about our free software commitment</InlineLink>.
                            </>,
                        ]}
                    />
                </div>
            </Section>

            {/* 10. Privacy */}
            <Section
                id="privacy"
                title="Your records belong to you"
                intro={
                    <p>
                        A job search holds some of the most sensitive information in your working life. CareerDocket is
                        built around keeping it yours.
                    </p>
                }
            >
                <FeatureGrid
                    features={[
                        {
                            title: 'No tracking',
                            description:
                                'No advertising, third-party analytics, trackers or external fonts. Pages load only from CareerDocket itself.',
                        },
                        {
                            title: 'Private by design',
                            description:
                                'Every record belongs to one account. Administrators manage accounts but can’t open your applications, notes or other employment records.',
                        },
                        {
                            title: 'Export or delete anytime',
                            description:
                                'Download all of your data, or delete your account and all of your employment records, from your account settings.',
                        },
                    ]}
                />
                <p className="mt-6 text-sm text-slate-600 dark:text-slate-400">
                    Read the <InlineLink href="/privacy">Privacy Policy</InlineLink> (a draft under review) and how{' '}
                    <InlineLink href="/security">CareerDocket protects your account</InlineLink>.
                </p>
            </Section>

            {/* 11. Community */}
            <Section
                id="community"
                tone="muted"
                title="Built in the open, with you"
                intro={
                    <p>
                        Code, documentation, accessibility feedback and ideas are all contributions. Responsible
                        AI-assisted contributions are welcome when a person reviews and stands behind them.
                    </p>
                }
            >
                <div className="flex flex-wrap gap-3">
                    <a href={REPOSITORY} className={primaryButton}>
                        Explore the repository
                    </a>
                    <Link href="/community" className={secondaryButton}>
                        Ways to contribute
                    </Link>
                    <Link href="/support" className={secondaryButton}>
                        Support the project
                    </Link>
                </div>
            </Section>

            {/* 12. FAQ */}
            <Section
                id="faq"
                title="Frequently asked questions"
                intro={
                    <p>
                        More answers on the <InlineLink href="/faq">FAQ page</InlineLink>.
                    </p>
                }
            >
                <Faq entries={faq.filter((entry) => entry.featured)} />
            </Section>

            {/* 13. Final call to action */}
            <CallToAction />
        </WebsiteLayout>
    );
}
