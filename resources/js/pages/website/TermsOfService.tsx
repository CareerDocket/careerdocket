import { Link, usePage } from '@inertiajs/react';

import { LegalDocument, OperatorDetails } from '@/components/website/LegalDocument';
import { REPOSITORY, repositoryFile } from '@/lib/project';
import type { SharedProps } from '@/types';

/*
 * Draft for maintainer and legal review. These Terms cover the hosted service only and must never restrict what the
 * MIT License allows. Change `TERMS.version` in src/legal.rs for a material change; see docs/legal.md.
 */
export default function TermsOfService() {
    const { legal } = usePage<SharedProps>().props;

    return (
        <LegalDocument
            document={legal.terms}
            summary={
                <p>
                    The rules for using the CareerDocket hosted service. They are separate from the MIT License, which
                    covers CareerDocket’s source code and is not limited by anything here.
                </p>
            }
            sections={[
                {
                    id: 'scope',
                    title: 'What these Terms cover',
                    body: (
                        <>
                            <p>
                                These Terms of Service are an agreement between you and the operator named below (“we”)
                                about your use of the CareerDocket service operated at this website and its Accounts and
                                App sites (“the service”). By creating an account, or by accepting these Terms when
                                asked, you agree to them.
                            </p>
                            <p>
                                They don’t cover CareerDocket installations operated by anyone else, and they don’t
                                cover CareerDocket’s source code (see <a href="#open-source">Open-source software</a>).
                            </p>
                        </>
                    ),
                },
                {
                    id: 'operator',
                    title: 'Who operates the service',
                    body: (
                        <>
                            <OperatorDetails />
                            <p>
                                CareerDocket Foundation Inc. is a proposed future organization. It has not been formed,
                                has no tax-exempt status and is not a party to these Terms.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'open-source',
                    title: 'Open-source software and the hosted service',
                    body: (
                        <>
                            <p>
                                CareerDocket’s source code is published under the{' '}
                                <a href={repositoryFile('LICENSE.md')}>MIT License</a>. That license, not these Terms,
                                governs how you may use, copy, modify, distribute, sublicense and host the software.
                                Nothing in these Terms limits or takes away any right the MIT License grants.
                            </p>
                            <p>
                                These Terms apply only to your use of the service that we operate: your account here and
                                the records stored here. You are free to run your own installation instead.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'eligibility',
                    title: 'Who can use the service',
                    body: (
                        <p>
                            The service is for individuals managing their own job search. [The operator must set any
                            minimum age and other eligibility requirements before these Terms are published.]
                        </p>
                    ),
                },
                {
                    id: 'account',
                    title: 'Your account and its security',
                    body: (
                        <ul>
                            <li>
                                Use an email address you control and keep it up to date, so you can verify your account
                                and reset your password.
                            </li>
                            <li>
                                An account is for one person. Don’t share your password or let others use your account.
                            </li>
                            <li>Use a strong password that you don’t use elsewhere, and sign out on shared devices.</li>
                            <li>
                                If you think someone else has used your account, change your password and contact us.
                            </li>
                        </ul>
                    ),
                },
                {
                    id: 'free',
                    title: 'Free for job seekers',
                    body: (
                        <p>
                            The service’s job seeker features are free. There are no premium job seeker features, trials
                            or usage fees, and these Terms don’t create any charge for you.
                        </p>
                    ),
                },
                {
                    id: 'donations',
                    title: 'Voluntary donations',
                    body: (
                        <p>
                            CareerDocket doesn’t accept donations at present. If donations are offered in the future,
                            they will be voluntary, and a donation will never unlock features, buy priority or give
                            anyone access to user data. No CareerDocket organization currently exists that can receive
                            tax-deductible donations.
                        </p>
                    ),
                },
                {
                    id: 'your-records',
                    title: 'Your records belong to you',
                    body: (
                        <>
                            <p>
                                You keep ownership of the records and other content you enter (“your content”). We don’t
                                claim any ownership of it.
                            </p>
                            <p>
                                You give us permission to store, copy, process, back up and display your content, and to
                                send the emails you ask for, only as needed to provide the service to you, keep it
                                secure and meet legal obligations. That permission ends when you delete your content or
                                your account, except for copies that remain in backups until those backups expire, as
                                described in the <Link href={legal.privacy.path}>Privacy Policy</Link>.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'responsibilities',
                    title: 'Your responsibilities',
                    body: (
                        <>
                            <p>
                                You are responsible for what you enter. When you record information about other people,
                                such as employer contacts or counselors, record only what you need for your own job
                                search, and only information you are allowed to keep.
                            </p>
                            <p>
                                Recording an employer, contact, agency, counselor or other provider does not notify them
                                or give them access to your records.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'acceptable-use',
                    title: 'Acceptable use',
                    body: (
                        <>
                            <p>Use the service only for your own job search records. You must not:</p>
                            <ul>
                                <li>break the law, or use the service to harass, threaten or harm anyone;</li>
                                <li>
                                    try to access another person’s account or records, or get around access controls;
                                </li>
                                <li>
                                    probe, scan or test the service for vulnerabilities. Report suspected
                                    vulnerabilities privately as described in the{' '}
                                    <a href={repositoryFile('SECURITY.md')}>security policy</a>, and test against an
                                    installation you run yourself;
                                </li>
                                <li>upload malicious code, or interfere with or overload the service;</li>
                                <li>create accounts by automated means, or scrape the service;</li>
                                <li>impersonate someone, or register with an email address you don’t control;</li>
                                <li>
                                    use the service to collect information about other people for purposes other than
                                    your own job search; or
                                </li>
                                <li>sell or resell access to your account on the service.</li>
                            </ul>
                            <p>
                                These rules apply to the service we operate. They don’t restrict what you do with the
                                source code under the MIT License.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'reports',
                    title: 'Employment reports and their limits',
                    body: (
                        <ul>
                            <li>
                                Reports and statistics are calculated only from the records you enter. They are as
                                complete and accurate as those records.
                            </li>
                            <li>
                                Reports are user-generated summaries. They are not official forms of any agency or
                                program, and an agency may require its own forms.
                            </li>
                            <li>
                                A report records what you entered. It is not a finding about any employer, and an
                                employer not responding is not counted as a rejection or as a statement of intent.
                            </li>
                            <li>
                                Check a report before you give it to anyone. Reports are not legal, financial or career
                                advice.
                            </li>
                        </ul>
                    ),
                },
                {
                    id: 'no-guarantee',
                    title: 'No guarantee of employment',
                    body: (
                        <p>
                            CareerDocket helps you organize and understand your job search. It doesn’t find you a job,
                            and using it doesn’t guarantee interviews, offers, employment or eligibility for any program
                            or benefit.
                        </p>
                    ),
                },
                {
                    id: 'availability',
                    title: 'Availability, maintenance and changes',
                    body: (
                        <>
                            <p>
                                CareerDocket is pre-release software maintained by its community. The service may be
                                unavailable at times, including for maintenance, and we don’t promise any particular
                                availability. We may add, change or remove features.
                            </p>
                            <p>
                                Keep your own exports of records that matter to you. [The operator must decide how much
                                notice it will give before shutting the service down or removing data.]
                            </p>
                        </>
                    ),
                },
                {
                    id: 'beta',
                    title: 'Beta testing',
                    body: (
                        <p>
                            We also run testing environments, such as a beta site, that say so in a banner on every
                            page. In a testing environment, enter fictional data only, expect records to be reset or
                            deleted without notice, and expect no availability or retention commitments. Testing
                            environments are not the service, and nothing entered in one carries over to it.
                        </p>
                    ),
                },
                {
                    id: 'suspension',
                    title: 'Suspension',
                    body: (
                        <p>
                            We may suspend an account that breaks these Terms, puts the service or other people at risk,
                            or when the law requires it. A suspended account is signed out and can’t sign in until it is
                            reinstated. Its records are not deleted by suspension. [The operator must decide how a
                            suspended account holder can appeal and obtain a copy of their data.]
                        </p>
                    ),
                },
                {
                    id: 'termination',
                    title: 'Ending your use of the service',
                    body: (
                        <p>
                            You can stop using the service at any time, and delete your account from your account
                            settings. [The operator must decide when, and with what notice, it may close an account
                            itself.] Sections of these Terms that by their nature should continue, such as the limits on
                            liability, continue after your account ends.
                        </p>
                    ),
                },
                {
                    id: 'export-and-deletion',
                    title: 'Exporting and deleting your data',
                    body: (
                        <p>
                            You can download all of your records as JSON from your account settings, and your
                            applications as CSV or Excel from the App, and you can delete your account with all of its
                            records. Downloading your data as JSON and deleting your account remain available in your
                            account settings even if you decline an updated version of these Terms; the CSV and Excel
                            exports are part of the App, which needs the current Terms. The{' '}
                            <Link href={legal.privacy.path}>Privacy Policy</Link> describes what deletion removes and
                            what remains in backups and security logs.
                        </p>
                    ),
                },
                {
                    id: 'third-parties',
                    title: 'Third-party services and links',
                    body: (
                        <p>
                            The service runs on hosting and email providers described in the Privacy Policy. It may also
                            show links you record, such as job postings, and links to other sites such as GitHub. We
                            don’t control other sites and aren’t responsible for their content or practices.
                        </p>
                    ),
                },
                {
                    id: 'intellectual-property',
                    title: 'Intellectual property',
                    body: (
                        <p>
                            CareerDocket’s source code and the documentation in its{' '}
                            <a href={REPOSITORY}>public repository</a> are available under the MIT License. Your content
                            remains yours. [The operator must decide whether the CareerDocket name and logo are subject
                            to any trademark policy.]
                        </p>
                    ),
                },
                {
                    id: 'warranty',
                    title: 'Disclaimer of warranties',
                    body: (
                        <p>
                            To the extent the law allows, the service is provided “as is” and “as available”, without
                            warranties of any kind, express or implied, including warranties of merchantability, fitness
                            for a particular purpose and non-infringement. [Requires legal review for the jurisdictions
                            that apply.]
                        </p>
                    ),
                },
                {
                    id: 'liability',
                    title: 'Limitation of liability',
                    body: (
                        <p>
                            To the extent the law allows, the operator and CareerDocket’s contributors are not liable
                            for indirect, incidental, special or consequential damages, or for lost data, opportunities
                            or earnings, arising from your use of the service. Some places don’t allow these limits, so
                            they may not apply to you. [Requires legal review, including any cap on liability.]
                        </p>
                    ),
                },
                {
                    id: 'disputes',
                    title: 'Disputes',
                    body: (
                        <p>
                            If you have a concern about the service, please contact us first so we can try to resolve it
                            informally. [The operator must choose the governing law and the forum for disputes. None has
                            been chosen, and none should be assumed.]
                        </p>
                    ),
                },
                {
                    id: 'changes',
                    title: 'Changes to these Terms',
                    body: (
                        <>
                            <p>
                                Each version of these Terms has a version identifier and dates at the top of the page.
                                Small corrections that don’t change their meaning keep the same version. When we make a
                                material change, we publish a new version, and you’ll be asked to review and accept it
                                the next time you sign in through CareerDocket Accounts to open the App. If you are
                                still signed in to the App, including through “Keep me signed in”, you may not be asked
                                until you sign in through Accounts again.
                            </p>
                            <p>
                                If you don’t accept a new version, you can still sign in to your account settings to
                                download all of your data as JSON or delete your account.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'contact',
                    title: 'Contact',
                    body: (
                        <>
                            <OperatorDetails />
                            <p>Please don’t put personal information or job search details in public GitHub issues.</p>
                        </>
                    ),
                },
            ]}
        />
    );
}
