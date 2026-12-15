import { CallToAction, CheckList, InlineLink, PageHero, Section } from '@/components/website/blocks';
import WebsiteLayout from '@/layouts/WebsiteLayout';
import { repositoryFile } from '@/lib/project';

export default function About() {
    return (
        <WebsiteLayout>
            <PageHero eyebrow="About" title="An employment management platform built for job seekers">
                <p>
                    CareerDocket exists so that anyone looking for work can keep an accurate, private record of their
                    search, understand how employers respond, and share that record when it helps them, at no cost.
                </p>
            </PageHero>

            <Section id="mission" title="Our mission">
                <div className="max-w-3xl space-y-4 text-slate-700 dark:text-slate-300">
                    <p>
                        Job searching often happens in scattered spreadsheets, inboxes and notebooks. Details get lost,
                        automatic emails are mistaken for real responses, and the barriers people face go unrecorded.
                    </p>
                    <p>
                        CareerDocket is community software, not a commercial product. It is free for every job seeker,
                        accessible by design, and built so that people own their own employment information.
                    </p>
                </div>
            </Section>

            <Section id="principles" tone="muted" title="What we hold to">
                <CheckList
                    items={[
                        'Free for job seekers, with no premium tier.',
                        'Privacy first: no advertising, trackers or sale of personal employment information.',
                        'Accessible: WCAG 2.2 level AA is the target for every page.',
                        'Honest analytics: silence is never treated as rejection, and every rate shows its denominator.',
                        'Open: MIT licensed, developed in public, and possible to self-host.',
                    ]}
                />
            </Section>

            <Section
                id="governance"
                title="Who runs CareerDocket"
                intro={
                    <p>
                        CareerDocket is currently led by its founder, with a documented path toward community
                        governance. Read the{' '}
                        <InlineLink href={repositoryFile('GOVERNANCE.md')}>governance document</InlineLink>.
                    </p>
                }
            >
                <div className="max-w-3xl space-y-4 text-slate-700 dark:text-slate-300">
                    <p>
                        A nonprofit organization, CareerDocket Foundation Inc., may be established in the future to
                        steward the project. It has not been established. CareerDocket is not currently a registered
                        nonprofit or a 501(c)(3) organization.
                    </p>
                </div>
            </Section>

            <CallToAction />
        </WebsiteLayout>
    );
}
