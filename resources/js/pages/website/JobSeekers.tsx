import { CallToAction, CheckList, InlineLink, PageHero, Screenshot, Section } from '@/components/website/blocks';
import WebsiteLayout from '@/layouts/WebsiteLayout';
import { screenshots } from '@/lib/website/screenshots';

export default function JobSeekers() {
    return (
        <WebsiteLayout>
            <PageHero eyebrow="For job seekers" title="Keep your whole job search in one place">
                <p>
                    Job searching is work. CareerDocket gives it a proper record, free, without ads or a premium tier,
                    and keeps that record under your control.
                </p>
            </PageHero>

            <Section
                id="organized"
                title="Stay organized without a spreadsheet"
                intro={<p>Record what you’ve applied for, where each application stands and what to do next.</p>}
            >
                <div className="grid gap-10 lg:grid-cols-2">
                    <CheckList
                        items={[
                            'See every application, its status and its full history.',
                            'Save openings you’re considering, and record why you passed on others.',
                            'Schedule interviews and set follow-up reminders so nothing slips.',
                            'Group your search into campaigns when you pursue more than one direction.',
                        ]}
                    />
                    <Screenshot
                        {...screenshots.applications}
                        caption="Applications, fictional demonstration account."
                    />
                </div>
            </Section>

            <Section
                id="honest"
                tone="muted"
                title="An honest picture of how it’s going"
                intro={
                    <p>
                        Applying and hearing nothing is discouraging. CareerDocket separates automatic acknowledgments
                        from replies written by a person, and records silence as silence, never as a verdict on you.
                    </p>
                }
            >
                <CheckList
                    items={[
                        'Response rates that count real human contact.',
                        'Employer responsiveness you can see across your whole search.',
                        'Barriers and unsuitable referrals documented, so the full context of your search is on record.',
                    ]}
                />
            </Section>

            <Section
                id="yours"
                title="Your information stays yours"
                intro={
                    <p>
                        CareerDocket doesn’t sell personal employment information, and has no advertising or trackers.
                        Export everything or delete your account whenever you choose.
                    </p>
                }
            >
                <p className="text-slate-700 dark:text-slate-300">
                    Working with a counselor or employment program? See how you can{' '}
                    <InlineLink href="/employment-assistance">share reports you create yourself</InlineLink>.
                </p>
            </Section>

            <CallToAction title="Start your free account" />
        </WebsiteLayout>
    );
}
