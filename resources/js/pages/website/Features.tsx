import {
    Availability,
    CallToAction,
    FeatureGrid,
    InlineLink,
    PageHero,
    Screenshot,
    Section,
} from '@/components/website/blocks';
import WebsiteLayout from '@/layouts/WebsiteLayout';
import { repositoryFile } from '@/lib/project';
import { screenshots } from '@/lib/website/screenshots';

const groups = [
    {
        id: 'tracking',
        title: 'Track your search',
        features: [
            {
                title: 'Job application tracking',
                description:
                    'Record each application with its employer, position, submission date and status. Status changes are kept in a dated history.',
            },
            {
                title: 'Employment search campaigns',
                description: 'Group applications and opportunities into campaigns and review each campaign’s activity.',
            },
            {
                title: 'Employment opportunity tracking',
                description:
                    'Save openings before you apply, note their requirements, and record why you decided not to pursue one.',
            },
            {
                title: 'Employers and contacts',
                description: 'Keep employers and the people you dealt with alongside every application.',
            },
            {
                title: 'Interviews',
                description: 'Schedule interviews, record their outcome and download a calendar file for each one.',
            },
            {
                title: 'Follow-up reminders',
                description:
                    'Set reminders in the app, with optional reminder emails that contain only the reminder title.',
            },
        ],
    },
    {
        id: 'responsiveness',
        title: 'Understand employer responsiveness',
        features: [
            {
                title: 'Automated versus human communications',
                description:
                    'Each employer communication is classified as a human response, an automated acknowledgment, unclassified, or not a response. You can correct the classification.',
            },
            {
                title: 'Employer responsiveness analytics',
                description: (
                    <>
                        Response, acknowledgment and interview rates show their denominator, report “n/a” rather than 0%
                        when there’s nothing to divide by, and never treat silence as rejection. See the{' '}
                        <InlineLink href={repositoryFile('docs/analytics.md')}>methodology</InlineLink>.
                    </>
                ),
            },
        ],
    },
    {
        id: 'assistance',
        title: 'Barriers, assistance and referrals',
        features: [
            {
                title: 'Employment barrier documentation',
                description:
                    'Record barriers such as driving, licensing, education, experience, schedule or physical requirements against the opportunities they affected.',
            },
            {
                title: 'Employment assistance and referrals',
                description:
                    'Keep the counselors, career centers and other providers helping you, the referrals they made, and whether each referral was suitable.',
            },
        ],
    },
    {
        id: 'reports',
        title: 'Reports and your data',
        features: [
            {
                title: 'Customizable employment reports',
                description:
                    'Choose the period, include or leave out notes, redact names and exclude employers or referral sources. Print reports or save them as PDF from your browser.',
            },
            {
                title: 'CSV and Excel exports',
                description: 'Export your applications as CSV or Excel (XLSX) spreadsheets.',
            },
            {
                title: 'Personal data ownership and export',
                description:
                    'Download all of your data as JSON at any time, and delete your account and all of your employment records.',
            },
        ],
    },
];

const planned = [
    'Server-generated PDF reports (today, save a report as PDF from your browser).',
    'Importing applications from CSV or Excel files.',
    'Document uploads, such as resume versions.',
    'Tags and saved filters.',
    'Email and calendar integrations, organization accounts, an agency portal and a public API.',
];

export default function Features() {
    return (
        <WebsiteLayout>
            <PageHero eyebrow="Features" title="What CareerDocket does today">
                <p>
                    Everything on this page is available now, free, for every account. Planned work is listed separately
                    at the end.
                </p>
            </PageHero>

            {groups.map((group, index) => (
                <Section key={group.id} id={group.id} title={group.title} tone={index % 2 === 1 ? 'muted' : 'plain'}>
                    <FeatureGrid features={group.features} />
                </Section>
            ))}

            <Section id="preview" title="A look inside">
                <div className="grid gap-10 lg:grid-cols-2">
                    <Screenshot {...screenshots.dashboard} caption="Dashboard, fictional demonstration account." />
                    <Screenshot {...screenshots.report} caption="Employment search report, fictional data." />
                </div>
            </Section>

            <Section
                id="planned"
                tone="muted"
                title="Planned, not yet available"
                intro={
                    <p>
                        These are on the <InlineLink href="/roadmap">roadmap</InlineLink> but aren’t part of
                        CareerDocket today.
                    </p>
                }
            >
                <ul className="space-y-3">
                    {planned.map((item) => (
                        <li key={item} className="flex flex-wrap items-center gap-3">
                            <Availability planned />
                            <span className="text-slate-700 dark:text-slate-300">{item}</span>
                        </li>
                    ))}
                </ul>
            </Section>

            <CallToAction />
        </WebsiteLayout>
    );
}
