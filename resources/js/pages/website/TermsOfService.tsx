import { Link, usePage } from '@inertiajs/react';

import { LegalDocument, OperatorDetails } from '@/components/website/LegalDocument';
import { REPOSITORY, repositoryFile } from '@/lib/project';
import type { SharedProps } from '@/types';

/*
 * These Terms cover the hosted service only and must never restrict what the MIT License allows. Change
 * `TERMS.version` in src/legal.rs for a material change, which asks every user to accept again; see docs/legal.md. Use
 * the Placeholder component for anything still to be filled in.
 */
export default function TermsOfService() {
    const { legal } = usePage<SharedProps>().props;

    return (
        <LegalDocument
            document={legal.terms}
            summary={
                <p>
                    The rules for using the CareerDocket service. They’re separate from the MIT License, which covers
                    CareerDocket’s source code and isn’t limited by anything here.
                </p>
            }
            sections={[
                {
                    id: 'scope',
                    title: 'About these Terms',
                    body: (
                        <>
                            <p>
                                These Terms are an agreement between you and the operator below (“we”) about using the
                                CareerDocket service at this website and its Accounts and App sites (“the service”). You
                                agree to them when you create an account, or when you accept an updated version.
                            </p>
                            <OperatorDetails />
                        </>
                    ),
                },
                {
                    id: 'open-source',
                    title: 'The software is open source',
                    body: (
                        <>
                            <p>
                                CareerDocket’s source code is available under the{' '}
                                <a href={repositoryFile('LICENSE.md')}>MIT License</a>. That license, not these Terms,
                                decides how you may use, copy, change, share and host the software, and nothing here
                                takes away any right it gives you.
                            </p>
                            <p>
                                These Terms cover only the service we run: your account here and the records you keep
                                here. You’re always free to run your own copy instead.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'eligibility',
                    title: 'Who can use the service',
                    body: (
                        <p>
                            The service is for individuals managing their own job search. You need to be old enough to
                            enter into this agreement where you live. The service isn’t meant for children.
                        </p>
                    ),
                },
                {
                    id: 'account',
                    title: 'Your account',
                    body: (
                        <ul>
                            <li>
                                Use an email address you control, so you can verify your account and reset your
                                password.
                            </li>
                            <li>
                                An account is for one person. Don’t share your password or let others use your account.
                            </li>
                            <li>
                                Use a strong password you don’t use elsewhere. If you think someone else has used your
                                account, change your password and let us know.
                            </li>
                        </ul>
                    ),
                },
                {
                    id: 'free',
                    title: 'Free for job seekers',
                    body: (
                        <p>
                            The service is free for job seekers. There are no paid job seeker features, trials or usage
                            fees. If we ever accept donations, they’ll be voluntary and won’t unlock features or give
                            anyone access to user data.
                        </p>
                    ),
                },
                {
                    id: 'your-records',
                    title: 'Your records are yours',
                    body: (
                        <p>
                            You own the records you enter. You allow us to store, copy, back up and display them, and to
                            send the emails you ask for, only so we can run the service for you, keep it secure and meet
                            our legal obligations. That permission ends when you delete the records or your account,
                            apart from copies in backups and the other exceptions explained in the{' '}
                            <Link href={legal.privacy.path}>Privacy Policy</Link>.
                        </p>
                    ),
                },
                {
                    id: 'acceptable-use',
                    title: 'Using the service responsibly',
                    body: (
                        <>
                            <p>
                                Use the service for your own job search. When you record information about other people,
                                such as employer contacts or counselors, keep it to what you need. Recording someone
                                doesn’t notify them or give them access to anything.
                            </p>
                            <p>Please don’t:</p>
                            <ul>
                                <li>break the law, or use the service to harass or harm anyone;</li>
                                <li>try to get into another person’s account or records;</li>
                                <li>
                                    probe or test the service for security weaknesses: report suspected problems
                                    privately as the <a href={repositoryFile('SECURITY.md')}>security policy</a>{' '}
                                    explains, and test against your own copy;
                                </li>
                                <li>upload malicious code, or disrupt or overload the service;</li>
                                <li>create accounts automatically, scrape the service or resell access to it; or</li>
                                <li>pretend to be someone else, or register with an email address that isn’t yours.</li>
                            </ul>
                            <p>These rules are about our service. They don’t limit what you do with the source code.</p>
                        </>
                    ),
                },
                {
                    id: 'reports',
                    title: 'Reports and what they show',
                    body: (
                        <>
                            <p>
                                Reports and statistics are worked out only from what you enter, so they’re only as
                                complete as your records. They aren’t official forms of any agency or program, and they
                                aren’t legal, financial or career advice. An employer not replying is never counted as a
                                rejection. Check a report before you share it.
                            </p>
                            <p>
                                CareerDocket helps you organize your job search. It can’t guarantee interviews, offers,
                                a job, or eligibility for any program or benefit.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'availability',
                    title: 'Availability and changes to the service',
                    body: (
                        <p>
                            CareerDocket is early-stage, open-source software. The service may sometimes be unavailable,
                            and features may change. Keep your own exports of records that matter to you. If we decide
                            to shut the service down, we’ll give you reasonable notice so you can download your data
                            first.
                        </p>
                    ),
                },
                {
                    id: 'beta',
                    title: 'Testing environments',
                    body: (
                        <p>
                            Testing sites, such as our beta site, say so in a banner on every page. Use only fictional
                            data there and expect records to be reset without notice. They aren’t the service, and
                            nothing carries over from them.
                        </p>
                    ),
                },
                {
                    id: 'suspension',
                    title: 'Suspending or closing accounts',
                    body: (
                        <>
                            <p>
                                We may suspend or close an account that breaks these Terms, puts the service or other
                                people at risk, or when the law requires it. A suspended account can’t sign in, but its
                                records aren’t deleted. Where it’s reasonable to, we’ll tell you first and give you a
                                chance to download your data. If you think we’ve made a mistake, contact us.
                            </p>
                            <p>
                                A suspended account can’t sign in to download or delete its data itself. If yours is
                                suspended, contact us using the details in <a href="#scope">About these Terms</a> to ask
                                for a copy of your data or for your account to be deleted.
                            </p>
                            <p>You can stop using the service and delete your account at any time.</p>
                        </>
                    ),
                },
                {
                    id: 'export-and-deletion',
                    title: 'Downloading and deleting your data',
                    body: (
                        <p>
                            You can download all of your records as a JSON file from your account settings, and delete
                            your account with everything in it. Both stay available even if you don’t accept an updated
                            version of these Terms. Spreadsheet downloads are part of the App, which needs the current
                            Terms. The <Link href={legal.privacy.path}>Privacy Policy</Link> explains what deletion
                            removes.
                        </p>
                    ),
                },
                {
                    id: 'third-parties',
                    title: 'Links to other sites',
                    body: (
                        <p>
                            The service may show links you’ve saved, such as job postings, and links to sites like
                            GitHub. We don’t control other sites and aren’t responsible for them.
                        </p>
                    ),
                },
                {
                    id: 'warranty',
                    title: 'No warranties',
                    body: (
                        <p>
                            We work to keep the service reliable, but we provide it “as is” and “as available”. As far
                            as the law allows, we make no promises about it beyond those in these Terms, including that
                            it will be uninterrupted, error-free or suitable for a particular purpose.
                        </p>
                    ),
                },
                {
                    id: 'liability',
                    title: 'Limits on liability',
                    body: (
                        <p>
                            As far as the law allows, we and CareerDocket’s contributors aren’t liable for indirect or
                            consequential losses, or for lost data, opportunities or earnings, arising from your use of
                            the service. Some places don’t allow these limits, so they may not apply to you, and nothing
                            in these Terms limits rights you have that the law doesn’t allow us to limit.
                        </p>
                    ),
                },
                {
                    id: 'disputes',
                    title: 'If something goes wrong',
                    body: (
                        <p>
                            If you have a problem with the service, please contact us first so we can try to sort it
                            out.
                        </p>
                    ),
                },
                {
                    id: 'changes',
                    title: 'Changes to these Terms',
                    body: (
                        <>
                            <p>
                                When we change these Terms in a way that matters, we’ll publish a new version here and
                                ask you to accept it before you keep using the App, even if you’re already signed in.
                                Small corrections that don’t change the meaning keep the same version.
                            </p>
                            <p>
                                If you don’t accept a new version, you can still sign in to your account settings to
                                download your data or delete your account.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'contact',
                    title: 'Contact',
                    body: (
                        <p>
                            Use the contact details in <a href="#scope">About these Terms</a>. Please don’t put personal
                            information in public GitHub issues. The source code is at{' '}
                            <a href={REPOSITORY}>github.com/CareerDocket/careerdocket</a>.
                        </p>
                    ),
                },
            ]}
        />
    );
}
