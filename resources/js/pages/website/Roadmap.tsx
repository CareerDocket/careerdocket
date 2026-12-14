import { Availability, CallToAction, InlineLink, PageHero, Section } from '@/components/website/blocks';
import WebsiteLayout from '@/layouts/WebsiteLayout';
import { repositoryFile } from '@/lib/project';

const available = [
    'Secure registration, sign-in, email verification and password reset',
    'Job search campaigns, employers, contacts and opportunities',
    'Applications with status history',
    'Employer communications, with automated acknowledgments separated from human responses',
    'Employment barriers and reasons for not pursuing opportunities',
    'Assistance providers and referrals',
    'Interviews with calendar files',
    'Follow-up reminders, with optional reminder emails',
    'Employer responsiveness analytics',
    'Printable employment search reports',
    'CSV and Excel export of applications, and a full JSON export of your data',
    'Account deletion that removes all of your employment records',
];

const next = [
    'The first production release, preceded by a public beta with fictional data at careerdocket.dev',
    'Server-generated PDF reports',
    'CSV and Excel import with column mapping, preview and duplicate detection',
    'Document uploads with private storage and versions',
    'Tags and saved filters',
    'Registration spam protection, health checks, backups and schedule monitoring',
    'Automated accessibility checks of rendered pages and browser end-to-end tests',
];

const later = [
    'Email and calendar integrations',
    'A browser extension',
    'A public API',
    'Organization accounts with consent-based sharing',
    'An agency portal and institutional reporting',
];

function List({ items, planned }: { items: string[]; planned?: boolean }) {
    return (
        <ul className="space-y-3">
            {items.map((item) => (
                <li key={item} className="flex flex-wrap items-center gap-3">
                    <Availability planned={planned} />
                    <span className="text-slate-700 dark:text-slate-300">{item}</span>
                </li>
            ))}
        </ul>
    );
}

export default function Roadmap() {
    return (
        <WebsiteLayout>
            <PageHero eyebrow="Roadmap" title="Where CareerDocket is today, and where it’s going">
                <p>
                    Planned items are intentions, not promises or dates, and none of them are available yet. The full,
                    current roadmap lives in the <InlineLink href={repositoryFile('ROADMAP.md')}>repository</InlineLink>
                    .
                </p>
            </PageHero>
            <Section id="available" title="Available now">
                <List items={available} />
            </Section>
            <Section id="next" tone="muted" title="Next">
                <List items={next} planned />
            </Section>
            <Section
                id="later"
                title="Later"
                intro={<p>Ideas being considered. Employer, agency and API products are not available today.</p>}
            >
                <List items={later} planned />
            </Section>
            <CallToAction />
        </WebsiteLayout>
    );
}
