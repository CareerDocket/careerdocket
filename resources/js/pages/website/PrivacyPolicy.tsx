import { Link, usePage } from '@inertiajs/react';

import { LegalDocument, OperatorDetails } from '@/components/website/LegalDocument';
import { REPOSITORY, repositoryFile } from '@/lib/project';
import type { SharedProps } from '@/types';

/*
 * Draft for maintainer and legal review. Every statement about what the software does must match the code; see
 * docs/legal.md before changing it, and change `PRIVACY.version` in src/legal.rs for a material change.
 */
export default function PrivacyPolicy() {
    const { legal } = usePage<SharedProps>().props;

    return (
        <LegalDocument
            document={legal.privacy}
            summary={
                <p>
                    What the CareerDocket hosted service keeps about you, why, who else processes it, and how to take it
                    with you or delete it. In short: your job search records are yours, CareerDocket does not sell
                    personal employment information, and it shows no advertising.
                </p>
            }
            sections={[
                {
                    id: 'scope',
                    title: 'What this policy covers',
                    body: (
                        <>
                            <p>
                                This policy covers the CareerDocket service operated at this website and its Accounts
                                and App sites (“the service”). It explains how the operator named below (“we”) handles
                                personal information in the service.
                            </p>
                            <p>
                                CareerDocket is also open-source software that anyone may run. This policy doesn’t cover
                                installations that other people or organizations operate; see{' '}
                                <a href="#self-hosted">Self-hosted installations</a>.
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
                                has no tax-exempt status and does not operate this service.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'summary',
                    title: 'The short version',
                    body: (
                        <ul>
                            <li>
                                Your employment records are private to your account. Recording a person or an
                                organization never gives them access.
                            </li>
                            <li>
                                We do not sell personal employment information, show advertising, or use behavioral
                                advertising.
                            </li>
                            <li>
                                The service uses no analytics, tracking or advertising scripts, external fonts or AI
                                services.
                            </li>
                            <li>
                                We use service providers to host the service and deliver email. They process information
                                only to provide those services to us.
                            </li>
                            <li>
                                You can download all of your data and delete your account at any time from your account
                                settings.
                            </li>
                        </ul>
                    ),
                },
                {
                    id: 'information-you-provide',
                    title: 'Information you provide',
                    body: (
                        <>
                            <h3>Account information</h3>
                            <p>
                                Your name, email address and password. We store your password only as a one-way hash,
                                never in a form that can be read back. We also store your time zone and display
                                preferences.
                            </p>
                            <h3>Employment records</h3>
                            <p>
                                The job search records you choose to enter: campaigns, opportunities, applications and
                                their status history, employer responses and other activity, closing reasons, offer
                                details and notes. You may record the names of the resume and cover letter versions you
                                used; the service doesn’t store resume or cover letter files.
                            </p>
                            <h3>Employer and contact information</h3>
                            <p>
                                Employers you record, and contacts at those employers, such as a recruiter’s name, job
                                title, email address, phone number and profile link. CareerDocket doesn’t contact these
                                people, notify them that you recorded them, or give them access to anything.
                            </p>
                            <h3>Employment barriers</h3>
                            <p>
                                Requirements or circumstances that affected an opportunity, such as a licence, travel or
                                transport requirement, with the category and description you choose. CareerDocket has no
                                fields for medical, disability or other protected characteristics. Description and note
                                fields store whatever you type, so we suggest describing the requirement rather than a
                                diagnosis or other sensitive detail.
                            </p>
                            <h3>Employment assistance and referrals</h3>
                            <p>
                                Agencies, programs and counselors you work with, a representative’s name and contact
                                details, your activities with them, and referrals they gave you. Recording an agency,
                                counselor or other provider does not give them access to your records. You decide
                                whether to share a report with them, and you do that yourself, outside CareerDocket.
                            </p>
                            <h3>Interviews and reminders</h3>
                            <p>
                                Interview dates, interviewers, locations, meeting links, preparation and follow-up notes
                                and outcomes, and reminders you create or that CareerDocket creates for your follow-ups.
                            </p>
                            <h3>Preferences</h3>
                            <p>
                                Job search preferences (employment types, workplace arrangements, target job titles and
                                follow-up thresholds) and whether you want reminder emails. Reminder emails are off
                                unless you turn them on.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'information-from-use',
                    title: 'Information created when you use the service',
                    body: (
                        <>
                            <h3>Authentication and session information</h3>
                            <p>
                                When you sign in, the service stores a session that records your account, your IP
                                address, your browser’s user agent and the time of your last activity. Expired sessions
                                are deleted automatically. If you choose “Keep me signed in”, a remember token is stored
                                for your account. Moving between the Accounts and App sites uses a single-use code that
                                expires after 60 seconds and is stored only as a hash. To slow down password guessing,
                                failed sign-in attempts are counted briefly by email address and IP address.
                            </p>
                            <p>
                                We record when you registered, when your email address was verified and, if it happens,
                                when an administrator suspended your account.
                            </p>
                            <h3>Security log</h3>
                            <p>
                                The service records security events: registrations, sign-ins and sign-outs, failed or
                                blocked sign-in attempts, password changes, account suspensions and reinstatements,
                                administrator role changes and account deletions. Each entry holds the event, a short
                                description, the account identifier where there is one, and the time. Security entries
                                never contain passwords, tokens, IP addresses, notes, correspondence or the contents of
                                your records.
                            </p>
                            <h3>Operational logs</h3>
                            <p>
                                Like most web services, the service and its hosting provider keep technical logs to run
                                and troubleshoot it. Application logs record details such as a request’s method, path,
                                status and duration, and errors; outside local development, request lines are kept only
                                when debug logging is turned on. Paths can include a record’s identifier but not its
                                contents, and a password reset link’s path includes its single-use reset token. The
                                hosting provider’s own request logs may include IP addresses. [The operator must confirm
                                how long the hosting provider keeps these logs.]
                            </p>
                        </>
                    ),
                },
                {
                    id: 'purposes',
                    title: 'Why we use information',
                    body: (
                        <>
                            <p>We use information only to:</p>
                            <ul>
                                <li>
                                    provide the service to you: store your records, compute your dashboard and reports,
                                    and produce your exports;
                                </li>
                                <li>
                                    create and secure your account: sign you in, verify your email address, reset your
                                    password and protect against abuse;
                                </li>
                                <li>send the emails described below;</li>
                                <li>keep the service running, diagnose problems and fix them;</li>
                                <li>
                                    enforce the <Link href={legal.terms.path}>Terms of Service</Link>; and
                                </li>
                                <li>meet legal obligations that apply to the operator.</li>
                            </ul>
                            <p>
                                We do not use your information for advertising or profiling, and we do not sell it. The
                                service doesn’t send your records to AI services.
                            </p>
                            <h3>Email</h3>
                            <p>
                                The service emails only you, at your account’s address: to verify your address, to reset
                                your password, and with reminders if you turn reminder emails on. Reminder emails
                                contain only the reminder’s title. CareerDocket never emails employers, contacts,
                                agencies or anyone else on your behalf, and sends no marketing email.
                            </p>
                            <p>
                                [The operator must state the legal bases for processing if laws that require them
                                apply.]
                            </p>
                        </>
                    ),
                },
                {
                    id: 'who-can-see',
                    title: 'Who can see your information',
                    body: (
                        <>
                            <p>
                                Your records are visible to you when you’re signed in. Other accounts can’t see them,
                                and a request for another account’s record is answered as if it didn’t exist.
                            </p>
                            <p>
                                Administrators of the service can see a list of accounts (name, email address and
                                whether the address is verified or the account is suspended), counts across the whole
                                service, and the security log. The administration area never shows anyone’s employment
                                records.
                            </p>
                            <p>
                                As with any hosted service, people who maintain the database and hosting infrastructure
                                have technical access to the stored data. [The operator must state who has that access
                                and when they may use it.]
                            </p>
                        </>
                    ),
                },
                {
                    id: 'providers',
                    title: 'Hosting and email providers',
                    body: (
                        <>
                            <p>
                                We rely on service providers that process personal information on our behalf to provide
                                their services to us. They are not permitted to use it for their own purposes. [The
                                operator must confirm the providers and their terms before publication.]
                            </p>
                            <ul>
                                <li>
                                    <strong>Hosting and database:</strong> the service is deployed on Laravel Cloud.
                                    [Confirm the provider, the database service once one is attached, the hosting region
                                    and any underlying infrastructure providers.]
                                </li>
                                <li>
                                    <strong>Email delivery:</strong> [Not yet selected: name the email delivery
                                    provider.] The provider handles the emails described above, including your email
                                    address and the message content.
                                </li>
                            </ul>
                        </>
                    ),
                },
                {
                    id: 'cookies',
                    title: 'Cookies and storage in your browser',
                    body: (
                        <>
                            <p>The service uses only cookies it needs to work:</p>
                            <ul>
                                <li>
                                    <strong>Session cookie:</strong> keeps you signed in. It is set separately by each
                                    CareerDocket site, is never shared between them, can’t be read by scripts, and is
                                    sent only over HTTPS when the site uses HTTPS.
                                </li>
                                <li>
                                    <strong>XSRF-TOKEN:</strong> protects forms against cross-site request forgery.
                                </li>
                                <li>
                                    <strong>Remember-me cookie:</strong> only if you choose “Keep me signed in”.
                                </li>
                            </ul>
                            <p>
                                There are no analytics, advertising or third-party cookies. To make the back button
                                fast, pages you visit are kept in your browser’s history in encrypted form, with the
                                encryption key in your browser’s session storage, which the browser clears when you
                                close the tab. Your light or dark appearance setting is saved in your account, not in
                                your browser.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'sharing',
                    title: 'When information is shared',
                    body: (
                        <>
                            <p>We do not sell personal information or share it for advertising. We share it only:</p>
                            <ul>
                                <li>with the service providers described above, to run the service;</li>
                                <li>
                                    when the law requires it. [The operator must describe how it responds to legal
                                    requests.]
                                </li>
                            </ul>
                            <p>
                                Reports and exports are downloaded by you. CareerDocket doesn’t send them anywhere. Once
                                you give a report to someone else, how they handle it is up to them.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'retention',
                    title: 'How long information is kept',
                    body: (
                        <>
                            <p>
                                We keep your account and records for as long as your account exists. Unused or
                                unverified accounts are not deleted automatically. [The operator must decide whether
                                inactive accounts are ever removed.]
                            </p>
                            <ul>
                                <li>Sessions are deleted automatically after they expire.</li>
                                <li>
                                    Security log entries remain after an account is deleted, holding only the account
                                    identifier and the events. They are removed when the operator runs the log cleanup,
                                    which by default removes entries older than 365 days. [The operator must decide and
                                    schedule the retention period.]
                                </li>
                                <li>Records of your agreement to the Terms are deleted with your account.</li>
                                <li>
                                    Email providers and the hosting provider keep their own logs for periods they set.
                                    [Confirm these periods.]
                                </li>
                            </ul>
                        </>
                    ),
                },
                {
                    id: 'backups',
                    title: 'Database backups',
                    body: (
                        <p>
                            Backups of the database may contain your information, including records you have deleted,
                            until those backups expire. [The operator must decide and publish how often backups are
                            made, how long they are kept and where they are stored. No retention period has been set
                            yet.]
                        </p>
                    ),
                },
                {
                    id: 'deletion',
                    title: 'Deleting your account',
                    body: (
                        <p>
                            You can delete your account from your account settings by confirming your password. Deletion
                            happens immediately and permanently removes your account and every record it owns:
                            campaigns, employers, contacts, opportunities, applications and their history, interviews,
                            assistance records, referrals, barriers, reminders, preferences and Terms acceptance
                            records. The deletion itself is recorded in the security log. Copies in backups remain until
                            those backups expire, and the security log entries described above remain until they are
                            cleaned up.
                        </p>
                    ),
                },
                {
                    id: 'export',
                    title: 'Exporting your data',
                    body: (
                        <p>
                            At any time you can download every record in your account as a JSON file from your account
                            settings, and your applications as a CSV or Excel spreadsheet from the App. The JSON export
                            describes its own format, so you can take your data to another tool or another CareerDocket
                            installation. The JSON download stays available even if you haven’t accepted an updated
                            version of the Terms of Service; the spreadsheet download is part of the App, which needs
                            the current Terms.
                        </p>
                    ),
                },
                {
                    id: 'choices',
                    title: 'Your choices',
                    body: (
                        <>
                            <ul>
                                <li>See and correct your records at any time in the App.</li>
                                <li>
                                    Change your name, email address, password and preferences in your account settings.
                                </li>
                                <li>Turn reminder emails on or off.</li>
                                <li>
                                    Leave notes out of reports, hide contact and representative names, or exclude
                                    employers and referral sources when you produce a report.
                                </li>
                                <li>Export your data or delete your account.</li>
                            </ul>
                            <p>
                                Depending on where you live, you may have other rights over your personal information.
                                To ask about them, use the contact details in <a href="#contact">Privacy questions</a>.
                                [The operator must decide which legal regimes apply and describe the related rights.]
                            </p>
                        </>
                    ),
                },
                {
                    id: 'security',
                    title: 'How information is protected',
                    body: (
                        <p>
                            The service keeps each account’s records separate, hashes passwords, rate-limits sign-in,
                            keeps session cookies to the site that set them, and applies a strict content security
                            policy. Read more on the <Link href={legal.security.path}>security page</Link>. No system is
                            perfectly secure, and we can’t promise that information will never be accessed without
                            permission.
                        </p>
                    ),
                },
                {
                    id: 'international',
                    title: 'Where information is processed',
                    body: (
                        <p>
                            Information is stored and processed where the hosting and email providers operate, which may
                            be in a country other than yours. [The operator must confirm the hosting region and describe
                            any safeguards for international transfers that apply.]
                        </p>
                    ),
                },
                {
                    id: 'age',
                    title: 'Age and children’s privacy',
                    body: (
                        <p>
                            CareerDocket is built for people managing their own job search and isn’t directed at
                            children. [The operator must set the minimum age for using the service and describe what
                            happens if a child’s account is discovered.]
                        </p>
                    ),
                },
                {
                    id: 'testing-environments',
                    title: 'Beta and demonstration environments',
                    body: (
                        <>
                            <p>
                                CareerDocket also runs testing environments, such as a beta site, to try changes before
                                they reach the service. Every page of a testing environment says so in a banner. Testing
                                environments:
                            </p>
                            <ul>
                                <li>
                                    are for fictional data only, and you shouldn’t enter real or confidential employment
                                    information;
                                </li>
                                <li>may reset or delete records at any time without notice;</li>
                                <li>
                                    run on their own infrastructure, separate from the service, with their own database,
                                    keys and email settings;
                                </li>
                                <li>never receive copies of the service’s records, database dumps or backups; and</li>
                                <li>don’t carry the service’s availability or retention commitments.</li>
                            </ul>
                            <p>
                                Demonstration data in a testing environment belongs to a clearly labeled demo account,
                                and every name in it is invented.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'self-hosted',
                    title: 'Self-hosted installations',
                    body: (
                        <>
                            <p>
                                CareerDocket’s source code is published under the MIT License, and anyone may run their
                                own installation. An installation run by someone else is operated independently: its
                                operator decides its privacy practices, retention, terms and infrastructure providers,
                                and is responsible for them. This policy doesn’t apply to it.
                            </p>
                            <p>
                                CareerDocket’s maintainers don’t receive, store or control information kept in
                                installations that others operate. The software doesn’t send usage data or records to
                                the maintainers.
                            </p>
                            <p>
                                Source code: <a href={REPOSITORY}>github.com/CareerDocket/careerdocket</a>
                            </p>
                        </>
                    ),
                },
                {
                    id: 'contact',
                    title: 'Privacy questions',
                    body: (
                        <>
                            <p>For questions about this policy or your information, contact the operator:</p>
                            <OperatorDetails />
                            <p>
                                Please don’t put personal information or job search details in public GitHub issues. To
                                report a security vulnerability, follow the private process in the{' '}
                                <a href={repositoryFile('SECURITY.md')}>security policy</a>.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'changes',
                    title: 'Changes to this policy',
                    body: (
                        <>
                            <p>
                                Each version of this policy has a version identifier and dates at the top of the page.
                                Small corrections that don’t change its meaning keep the same version. When we make a
                                material change, we publish a new version and ask you to review it with the Terms of
                                Service before you can keep using the App, even if you are already signed in.
                            </p>
                            <p>
                                You can download all of your data as JSON and delete your account from your account
                                settings at any time, whether or not you accept a new version. Your account settings
                                show which version you last reviewed.
                            </p>
                        </>
                    ),
                },
            ]}
        />
    );
}
