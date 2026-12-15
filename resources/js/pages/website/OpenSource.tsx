import { CallToAction, CheckList, FeatureGrid, InlineLink, PageHero, Section } from '@/components/website/blocks';
import WebsiteLayout from '@/layouts/WebsiteLayout';
import { REPOSITORY, repositoryFile } from '@/lib/project';

export default function OpenSource() {
    return (
        <WebsiteLayout>
            <PageHero eyebrow="Free and open source" title="Free for job seekers. Open to everyone.">
                <p>
                    CareerDocket is free software released under the MIT License. Its job seeker features are free, and
                    anyone may read, use, change and host the code.
                </p>
            </PageHero>

            <Section id="commitment" title="Our commitment to job seekers">
                <CheckList
                    items={[
                        'Every job seeker feature is free to use.',
                        'There are no premium job seeker features, trials or usage limits.',
                        'Donations are voluntary and never unlock features.',
                        'CareerDocket does not sell personal employment information.',
                    ]}
                />
            </Section>

            <Section
                id="license"
                tone="muted"
                title="MIT licensed"
                intro={
                    <p>
                        The MIT License lets anyone use, copy, modify and distribute CareerDocket, including for their
                        own organization, as long as the copyright and license notice are kept. Read the{' '}
                        <InlineLink href={repositoryFile('LICENSE.md')}>license</InlineLink>.
                    </p>
                }
            />

            <Section
                id="self-hosting"
                title="Host it yourself"
                intro={
                    <p>
                        You don’t have to use the hosted service. The repository includes a Docker image, a Docker
                        Compose setup with PostgreSQL, and a self-hosting guide.
                    </p>
                }
            >
                <FeatureGrid
                    columns={2}
                    features={[
                        {
                            title: 'Self-hosting guide',
                            description: (
                                <InlineLink href={repositoryFile('docs/deployment/self-hosting.md')}>
                                    Deploy with Docker Compose
                                </InlineLink>
                            ),
                        },
                        {
                            title: 'Source code',
                            description: (
                                <InlineLink href={REPOSITORY}>github.com/CareerDocket/careerdocket</InlineLink>
                            ),
                        },
                    ]}
                />
            </Section>

            <Section
                id="built-with"
                tone="muted"
                title="How it’s built"
                intro={
                    <p>
                        CareerDocket is written in Rust with Laravel for Rust, PostgreSQL, React, TypeScript, Inertia
                        and Tailwind CSS. Read the{' '}
                        <InlineLink href={repositoryFile('docs/architecture.md')}>architecture overview</InlineLink>.
                    </p>
                }
            />

            <CallToAction />
        </WebsiteLayout>
    );
}
