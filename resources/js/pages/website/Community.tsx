import { CallToAction, FeatureGrid, InlineLink, PageHero, Section } from '@/components/website/blocks';
import WebsiteLayout from '@/layouts/WebsiteLayout';
import { ISSUES, REPOSITORY, repositoryFile } from '@/lib/project';

export default function Community() {
    return (
        <WebsiteLayout>
            <PageHero eyebrow="Community" title="Help build CareerDocket">
                <p>
                    CareerDocket is developed in public on <InlineLink href={REPOSITORY}>GitHub</InlineLink>.
                    Contributions of every size are welcome, and you don’t need permission to comment on an issue or
                    pull request.
                </p>
            </PageHero>

            <Section id="ways" title="Ways to contribute">
                <FeatureGrid
                    features={[
                        {
                            title: 'Report a problem',
                            description: (
                                <>
                                    Found a bug or an accessibility barrier?{' '}
                                    <InlineLink href={ISSUES}>Open an issue</InlineLink>. Report security
                                    vulnerabilities privately instead, as described in the{' '}
                                    <InlineLink href={repositoryFile('SECURITY.md')}>security policy</InlineLink>.
                                </>
                            ),
                        },
                        {
                            title: 'Suggest an improvement',
                            description:
                                'Describe the problem you’re trying to solve. Larger changes start as an issue or an RFC so they can be discussed first.',
                        },
                        {
                            title: 'Write code or documentation',
                            description: (
                                <>
                                    Start with the{' '}
                                    <InlineLink href={repositoryFile('CONTRIBUTING.md')}>
                                        contribution guidelines
                                    </InlineLink>
                                    . Branch from <code>develop</code> and open your pull request into{' '}
                                    <code>develop</code>.
                                </>
                            ),
                        },
                        {
                            title: 'Share accessibility feedback',
                            description:
                                'Tell us what is hard to use with a screen reader, keyboard, magnification or any other way you use the web.',
                        },
                        {
                            title: 'Review and test',
                            description: 'Try changes, review pull requests and help confirm reported issues.',
                        },
                        {
                            title: 'Spread the word',
                            description: 'Tell job seekers and the people who support them that CareerDocket exists.',
                        },
                    ]}
                />
            </Section>

            <Section
                id="ai"
                tone="muted"
                title="AI-assisted contributions are welcome"
                intro={
                    <p>
                        You may use AI tools responsibly. You remain accountable for everything you submit: verify that
                        it works, disclose substantial AI assistance, and never paste anyone’s real job search records
                        into an AI tool. Read the{' '}
                        <InlineLink href={repositoryFile('docs/governance/ai-contributions.md')}>
                            AI contribution policy
                        </InlineLink>
                        .
                    </p>
                }
            />

            <Section id="guidelines" title="How the project works">
                <FeatureGrid
                    features={[
                        {
                            title: 'Governance',
                            description: (
                                <InlineLink href={repositoryFile('GOVERNANCE.md')}>How decisions are made</InlineLink>
                            ),
                        },
                        {
                            title: 'Code of Conduct',
                            description: (
                                <InlineLink href={repositoryFile('CODE_OF_CONDUCT.md')}>
                                    Expectations for everyone taking part
                                </InlineLink>
                            ),
                        },
                        {
                            title: 'Roadmap',
                            description: <InlineLink href="/roadmap">What’s available and what’s planned</InlineLink>,
                        },
                    ]}
                />
            </Section>

            <CallToAction />
        </WebsiteLayout>
    );
}
