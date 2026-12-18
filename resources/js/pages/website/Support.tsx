import { usePage } from '@inertiajs/react';

import { CallToAction, FeatureGrid, InlineLink, PageHero, Section } from '@/components/website/blocks';
import WebsiteLayout from '@/layouts/WebsiteLayout';
import { ISSUES, REPOSITORY, repositoryFile } from '@/lib/project';
import type { SharedProps } from '@/types';

export default function Support() {
    const { links } = usePage<SharedProps>().props;

    return (
        <WebsiteLayout>
            <PageHero eyebrow="Support" title="Get help, report a problem, or support the project">
                <p>
                    CareerDocket is maintained by its community. Support happens in public on GitHub, except for
                    security reports, which are private.
                </p>
            </PageHero>

            <Section id="help" title="Help with your account">
                <FeatureGrid
                    features={[
                        {
                            title: 'Can’t sign in?',
                            description: (
                                <>
                                    Use “Forgot your password?” on the{' '}
                                    <InlineLink href={links.login}>sign-in page</InlineLink> to get a reset link by
                                    email.
                                </>
                            ),
                        },
                        {
                            title: 'Export or delete your data',
                            description:
                                'Signed in, open your account settings to download all of your data or delete your account and all of your employment records.',
                        },
                        {
                            title: 'Questions about how it works',
                            description: (
                                <>
                                    Start with the <InlineLink href="/faq">frequently asked questions</InlineLink>.
                                </>
                            ),
                        },
                    ]}
                />
            </Section>

            <Section id="problems" tone="muted" title="Report a problem">
                <FeatureGrid
                    columns={2}
                    features={[
                        {
                            title: 'Bugs and accessibility barriers',
                            description: (
                                <>
                                    <InlineLink href={ISSUES}>Open an issue on GitHub</InlineLink>. Describe what you
                                    expected and what happened. Never include your real job search records, passwords or
                                    other personal information, because issues are public.
                                </>
                            ),
                        },
                        {
                            title: 'Security vulnerabilities',
                            description: (
                                <>
                                    Don’t open a public issue. Follow the{' '}
                                    <InlineLink href={repositoryFile('SECURITY.md')}>security policy</InlineLink> to
                                    report it privately.
                                </>
                            ),
                        },
                    ]}
                />
            </Section>

            <Section id="legal" title="Privacy, terms and security">
                <FeatureGrid
                    features={[
                        {
                            title: 'Privacy Policy',
                            description: (
                                <>
                                    What the hosted service keeps, why, and how to export or delete it.{' '}
                                    <InlineLink href="/privacy">Read the Privacy Policy</InlineLink>
                                </>
                            ),
                        },
                        {
                            title: 'Terms of Service',
                            description: (
                                <>
                                    The rules for the hosted service, separate from the MIT License.{' '}
                                    <InlineLink href="/terms">Read the Terms</InlineLink>
                                </>
                            ),
                        },
                        {
                            title: 'Security',
                            description: (
                                <>
                                    How accounts are protected and how to report a vulnerability.{' '}
                                    <InlineLink href="/security">Read about security</InlineLink>
                                </>
                            ),
                        },
                    ]}
                />
            </Section>

            <Section id="support-project" tone="muted" title="Support the project">
                <FeatureGrid
                    features={[
                        {
                            title: 'Contribute',
                            description: (
                                <>
                                    Code, documentation, testing and feedback all help.{' '}
                                    <InlineLink href="/community">Ways to contribute</InlineLink>
                                </>
                            ),
                        },
                        {
                            title: 'Share CareerDocket',
                            description: 'Tell job seekers, counselors and career centers about it.',
                        },
                        {
                            title: 'Donate',
                            description: links.donate ? (
                                <>
                                    Donations are voluntary and never unlock features.{' '}
                                    <InlineLink href={links.donate}>Donate to CareerDocket</InlineLink>
                                </>
                            ) : (
                                'CareerDocket doesn’t accept donations yet. Contributing and sharing are the best ways to help today.'
                            ),
                        },
                    ]}
                />
                <p className="mt-6 text-sm text-slate-600 dark:text-slate-400">
                    Source code: <InlineLink href={REPOSITORY}>github.com/CareerDocket/careerdocket</InlineLink>
                </p>
            </Section>

            <CallToAction />
        </WebsiteLayout>
    );
}
