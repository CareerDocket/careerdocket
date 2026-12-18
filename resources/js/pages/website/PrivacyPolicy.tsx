import { Link, usePage } from '@inertiajs/react';

import { LegalDocument, OperatorDetails } from '@/components/website/LegalDocument';
import { REPOSITORY, repositoryFile } from '@/lib/project';
import type { SharedProps } from '@/types';

/*
 * Every statement about what the software does must match the code; see docs/legal.md before changing it. Describe
 * providers by what they do, not by the infrastructure behind them (that belongs in docs/deployment/). Change
 * `PRIVACY.version` in src/legal.rs for a material change. Write anything still to be filled in with the Placeholder component.
 */
export default function PrivacyPolicy() {
    const { legal } = usePage<SharedProps>().props;

    return (
        <LegalDocument
            document={legal.privacy}
            summary={
                <p>
                    What the CareerDocket service keeps about you, why, who helps us run it, and how you can take your
                    data with you or delete it. Your job search records are yours. We don’t sell them, we don’t show
                    ads, and we don’t track you.
                </p>
            }
            sections={[
                {
                    id: 'summary',
                    title: 'The short version',
                    body: (
                        <ul>
                            <li>
                                Your job search records are private to your account. Writing down a person or an
                                employer never gives them access, and CareerDocket never contacts them.
                            </li>
                            <li>
                                We don’t sell personal information, show advertising, or use analytics or tracking
                                tools. We don’t send your records to AI services.
                            </li>
                            <li>
                                A small number of service providers help us run the service, such as hosting and email
                                delivery. They may use your information only to provide that service to us.
                            </li>
                            <li>
                                You can download all of your data, or delete your account and everything in it, at any
                                time from your account settings.
                            </li>
                        </ul>
                    ),
                },
                {
                    id: 'scope',
                    title: 'Who we are and what this policy covers',
                    body: (
                        <>
                            <p>
                                This policy covers the CareerDocket service at this website and its Accounts and App
                                sites (“the service”), run by the operator below (“we”).
                            </p>
                            <OperatorDetails />
                            <p>
                                CareerDocket is also open-source software that anyone can run. This policy doesn’t cover
                                copies run by other people or organizations; see{' '}
                                <a href="#self-hosted">Other CareerDocket installations</a>.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'information-you-provide',
                    title: 'Information you give us',
                    body: (
                        <>
                            <ul>
                                <li>
                                    <strong>Your account:</strong> your name, email address and password (stored only as
                                    a one-way hash that can’t be turned back into your password), your time zone and
                                    display preferences.
                                </li>
                                <li>
                                    <strong>Your job search records:</strong> campaigns, opportunities, applications and
                                    their status history, employer responses, interviews, offers, reminders and notes.
                                    You can record which version of a resume or cover letter you used, but the service
                                    doesn’t store the files themselves.
                                </li>
                                <li>
                                    <strong>People and organizations you record:</strong> employers, contacts such as a
                                    recruiter’s name and contact details, and employment agencies, programs and
                                    counselors you work with, along with referrals and activities.
                                </li>
                                <li>
                                    <strong>Employment barriers:</strong> requirements or circumstances that affected an
                                    opportunity, such as a licence or transport requirement. There are no fields for
                                    health, disability or other sensitive characteristics, but free-text fields store
                                    whatever you type, so we suggest describing the requirement rather than sensitive
                                    personal details.
                                </li>
                                <li>
                                    <strong>Preferences:</strong> your job search preferences and whether you want
                                    reminder emails (they’re off unless you turn them on).
                                </li>
                            </ul>
                        </>
                    ),
                },
                {
                    id: 'information-from-use',
                    title: 'Information created when you use the service',
                    body: (
                        <ul>
                            <li>
                                <strong>Sign-in sessions:</strong> while you’re signed in, the service stores a session
                                with your IP address, your browser’s description of itself (its “user agent”) and when
                                you were last active. Expired sessions are deleted automatically. “Keep me signed in”
                                stores a token for your account. To limit password guessing, failed sign-ins are counted
                                for a short time by email address and IP address.
                            </li>
                            <li>
                                <strong>Account history:</strong> when you registered, verified your email address and
                                agreed to the Terms of Service (with the versions of the Terms and of this policy you
                                were shown), and whether your account has been suspended.
                            </li>
                            <li>
                                <strong>Security log:</strong> sign-ins and sign-outs, failed or blocked sign-in
                                attempts, registrations, password changes, suspensions, administrator changes and
                                account deletions, with the time and the account involved. It never contains passwords,
                                tokens, IP addresses, notes or the contents of your records.
                            </li>
                            <li>
                                <strong>Technical logs:</strong> like most websites, the service and its hosting
                                provider keep logs to run the service and fix problems, such as errors and the addresses
                                of pages requested. Page addresses can include a record’s identifier, but not its
                                contents, and a password reset link’s address includes its one-time code. The hosting
                                provider’s logs may include IP addresses.
                            </li>
                        </ul>
                    ),
                },
                {
                    id: 'purposes',
                    title: 'How we use information',
                    body: (
                        <>
                            <p>We use information only to:</p>
                            <ul>
                                <li>provide the service: store your records and produce your reports and exports;</li>
                                <li>
                                    run your account: sign you in, verify your email address and reset your password;
                                </li>
                                <li>send you the emails described below;</li>
                                <li>keep the service and your account secure, and prevent abuse;</li>
                                <li>keep the service working and fix problems; and</li>
                                <li>meet our legal obligations.</li>
                            </ul>
                            <p>
                                Where the law asks us to state a legal basis, we rely on providing the service you asked
                                for, our legitimate interest in keeping the service secure and working, and our legal
                                obligations. We don’t use your information for advertising or profiling.
                            </p>
                            <h3>Email</h3>
                            <p>
                                We email only you, at your account’s address: to verify your address, to reset your
                                password, and to send reminders if you turn reminder emails on. A reminder email
                                contains only the reminder’s title. We never email employers, contacts or anyone else on
                                your behalf, and we don’t send marketing email.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'who-can-see',
                    title: 'Who can see your information',
                    body: (
                        <ul>
                            <li>
                                <strong>You.</strong> Other accounts can’t see your records.
                            </li>
                            <li>
                                <strong>Administrators</strong> of the service can see the list of accounts (name, email
                                address, and whether it’s verified or suspended), totals across the service and the
                                security log. They can’t see anyone’s job search records through the service.
                            </li>
                            <li>
                                <strong>People who run the infrastructure</strong> have technical access to stored data,
                                as with any hosted service. We look at account data only when we need to run, secure or
                                fix the service, when you ask us to, or when the law requires it.
                            </li>
                        </ul>
                    ),
                },
                {
                    id: 'providers',
                    title: 'Service providers',
                    body: (
                        <>
                            <p>We use service providers for:</p>
                            <ul>
                                <li>
                                    <strong>Hosting, networking and security:</strong> running and protecting the
                                    servers and network the service uses.
                                </li>
                                <li>
                                    <strong>Database:</strong> storing your account and records, and any backups of
                                    them.
                                </li>
                                <li>
                                    <strong>Email delivery:</strong> sending the emails described above, which means
                                    handling your email address and the message.
                                </li>
                            </ul>
                            <p>
                                They process information on our behalf, only to provide their service to us. If the law
                                where you live gives you the right to know which providers we use, ask us using the
                                contact details above.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'sharing',
                    title: 'When we share information',
                    body: (
                        <>
                            <p>
                                We don’t sell personal information or share it for advertising. We share it only with
                                the service providers above, and when the law requires us to.
                            </p>
                            <p>
                                Reports and exports are downloaded by you. CareerDocket doesn’t send them anywhere, and
                                once you share one, how others use it is up to them.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'cookies',
                    title: 'Cookies and browser storage',
                    body: (
                        <>
                            <p>The service uses only the cookies it needs to work:</p>
                            <ul>
                                <li>
                                    a <strong>session cookie</strong> to keep you signed in, set separately by each
                                    CareerDocket site and never shared between them;
                                </li>
                                <li>
                                    an <strong>XSRF-TOKEN</strong> cookie that protects forms from cross-site attacks;
                                    and
                                </li>
                                <li>
                                    a <strong>remember-me cookie</strong>, only if you choose “Keep me signed in”.
                                </li>
                            </ul>
                            <p>
                                To make the back button fast, pages you visit are kept in your browser’s history in
                                encrypted form, with the key in session storage that your browser clears when you close
                                the tab. There are no analytics, advertising or third-party cookies.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'retention',
                    title: 'How long we keep information',
                    body: (
                        <ul>
                            <li>
                                <strong>Your account and records:</strong> until you delete them or your account. We
                                don’t delete inactive or unverified accounts automatically.
                            </li>
                            <li>
                                <strong>Sign-in sessions:</strong> until they expire, when they are deleted
                                automatically.
                            </li>
                            <li>
                                <strong>Records of your agreement to the Terms:</strong> for as long as your account
                                exists. They are deleted with it.
                            </li>
                            <li>
                                <strong>Security log entries:</strong> kept until we remove them. The service doesn’t
                                remove old entries automatically yet, so at present they are kept indefinitely. They
                                stay after an account is deleted, holding only the account’s identifier and the events.
                            </li>
                            <li>
                                <strong>Backups:</strong> backups of the database may contain your information,
                                including records you’ve deleted, until they’re replaced or expire.
                            </li>
                            <li>
                                <strong>Provider logs:</strong> our providers keep their own technical logs for periods
                                they set.
                            </li>
                        </ul>
                    ),
                },
                {
                    id: 'your-control',
                    title: 'Your data, your control',
                    body: (
                        <>
                            <ul>
                                <li>See, correct and delete your records at any time in the App.</li>
                                <li>Change your name, email address, password and preferences in your settings.</li>
                                <li>Turn reminder emails on or off.</li>
                                <li>
                                    Leave notes out of reports, hide names, or exclude employers and referral sources
                                    when you create a report.
                                </li>
                                <li>
                                    <strong>Export:</strong> download every record in your account as a JSON file from
                                    your account settings, and your applications as a spreadsheet from the App. The JSON
                                    file describes its own format, so you can take your data to another tool or another
                                    CareerDocket installation. The JSON download stays available even if you haven’t
                                    accepted an updated version of the Terms.
                                </li>
                                <li>
                                    <strong>Delete your account:</strong> from your account settings, after confirming
                                    your password. Your account and everything in it are deleted immediately, apart from
                                    the security log entries and backups described above.
                                </li>
                            </ul>
                            <p>
                                If your account is suspended, you can’t sign in to do these things yourself. Contact us
                                at the address in <a href="#scope">Who we are</a> to ask for a copy of your data or for
                                your account to be deleted.
                            </p>
                            <p>
                                Depending on where you live, you may have other rights, such as asking for a copy of
                                your information, objecting to how it’s used, or complaining to a data protection
                                authority. You can do most of this yourself in the service; for anything else, contact
                                us.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'security',
                    title: 'Keeping information safe',
                    body: (
                        <p>
                            We keep each account’s records separate, store passwords only as hashes, limit sign-in
                            attempts and use secure cookies. The <Link href={legal.security.path}>Security page</Link>{' '}
                            explains more. No service is perfectly secure, so we can’t promise that information will
                            never be accessed without permission.
                        </p>
                    ),
                },
                {
                    id: 'international',
                    title: 'Where information is processed',
                    body: <p>Our providers may store and process information in a country other than yours.</p>,
                },
                {
                    id: 'age',
                    title: 'Children',
                    body: (
                        <p>
                            The service is for people managing their own job search and isn’t meant for children. You
                            need to be old enough to agree to the <Link href={legal.terms.path}>Terms of Service</Link>{' '}
                            where you live. If you believe a child has created an account, contact us and we’ll delete
                            it.
                        </p>
                    ),
                },
                {
                    id: 'testing-environments',
                    title: 'Testing environments',
                    body: (
                        <p>
                            We also run testing sites, such as a beta site, which say so in a banner on every page. They
                            are for fictional data only, may be reset at any time, run separately from the service, and
                            never receive copies of the service’s data. Please don’t enter real or confidential
                            information there.
                        </p>
                    ),
                },
                {
                    id: 'self-hosted',
                    title: 'Other CareerDocket installations',
                    body: (
                        <p>
                            CareerDocket’s <a href={REPOSITORY}>source code</a> is published under the MIT License, so
                            anyone can run their own copy. Whoever runs that copy is responsible for its privacy
                            practices, and this policy doesn’t apply to it. The software doesn’t send usage data or
                            records to CareerDocket’s maintainers.
                        </p>
                    ),
                },
                {
                    id: 'contact',
                    title: 'Questions',
                    body: (
                        <>
                            <p>
                                For questions about this policy or your information, use the contact details in{' '}
                                <a href="#scope">Who we are</a>. Please don’t put personal information in public GitHub
                                issues. To report a security problem, follow the{' '}
                                <a href={repositoryFile('SECURITY.md')}>security policy</a>.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'changes',
                    title: 'Changes to this policy',
                    body: (
                        <p>
                            When we change this policy, we’ll publish the new version here with a new date. If a change
                            significantly affects how we use your information, we’ll tell you before it takes effect,
                            and we’ll ask for your consent where the law requires it. Updates to this policy don’t
                            require you to accept the Terms of Service again.
                        </p>
                    ),
                },
            ]}
        />
    );
}
