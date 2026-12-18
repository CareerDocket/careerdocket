import { Link, usePage } from '@inertiajs/react';

import { LegalDocument } from '@/components/website/LegalDocument';
import { REPOSITORY, repositoryFile } from '@/lib/project';
import type { SharedProps } from '@/types';

const SECURITY_POLICY = repositoryFile('SECURITY.md');
const REPORT_VULNERABILITY = `${REPOSITORY}/security/advisories/new`;

/*
 * Describes protections the code actually has, and is updated whenever they change: it's information, not an agreement,
 * so it has no version and nobody accepts it. Never list credentials, infrastructure details or unfixed issues here.
 */
export default function Security() {
    const { legal } = usePage<SharedProps>().props;

    return (
        <LegalDocument
            document={legal.security}
            summary={
                <p>
                    How CareerDocket protects accounts and job search records, and how to report a security problem
                    privately. CareerDocket is open source, so you can check every statement here against the code. This
                    page is updated as the software changes.
                </p>
            }
            sections={[
                {
                    id: 'privacy-first',
                    title: 'Privacy-first design',
                    body: (
                        <ul>
                            <li>
                                CareerDocket collects only what a job search record needs, with no medical, disability
                                or protected-characteristic fields.
                            </li>
                            <li>
                                Pages load no analytics, advertising or tracking scripts, no external fonts and no AI
                                services.
                            </li>
                            <li>
                                In production, a content security policy allows scripts and connections only from
                                CareerDocket’s own site.
                            </li>
                            <li>
                                Email goes only to the account holder, and reminder emails contain only the reminder’s
                                title.
                            </li>
                            <li>
                                Passwords, tokens, notes and correspondence are never written to the security log.
                                Passwords, notes and correspondence are never written to application logs either.
                            </li>
                        </ul>
                    ),
                },
                {
                    id: 'isolation',
                    title: 'Account isolation',
                    body: (
                        <>
                            <p>
                                Every record belongs to exactly one account, and every query for records is limited to
                                the signed-in account before anything else is applied. A request for another account’s
                                record gets the same “not found” answer as a record that doesn’t exist, so it doesn’t
                                reveal that the record exists. Forms that refer to other records accept only records in
                                your own account.
                            </p>
                            <p>
                                Automated tests try to read and change records across accounts for every part of the
                                App. Record identifiers are random-looking UUIDs, but they are never treated as proof of
                                access.
                            </p>
                            <p>Administrators see account details and totals, never anyone’s employment records.</p>
                        </>
                    ),
                },
                {
                    id: 'authentication',
                    title: 'Secure authentication',
                    body: (
                        <ul>
                            <li>
                                Passwords must be at least 12 characters with a letter and a number, and are stored only
                                as bcrypt hashes.
                            </li>
                            <li>
                                Sign-in, registration, password reset, email verification and password confirmation are
                                rate-limited.
                            </li>
                            <li>You must verify your email address before using the App.</li>
                            <li>
                                Changing your password signs out your other sessions, and signing out ends every session
                                that came from that sign-in.
                            </li>
                            <li>
                                Administration needs the administrator role, a recent password confirmation and a fresh
                                sign-in at least every eight hours.
                            </li>
                        </ul>
                    ),
                },
                {
                    id: 'sessions',
                    title: 'Host-specific session cookies',
                    body: (
                        <>
                            <p>
                                The website, Accounts, the App and administration each run on their own host, and each
                                keeps its own session cookie. Session cookies are never shared across subdomains, can’t
                                be read by scripts (HttpOnly), aren’t sent with cross-site form posts (SameSite=Lax),
                                and are sent only over HTTPS when the site uses HTTPS.
                            </p>
                            <p>
                                You sign in once, at Accounts. Accounts then passes you to the App with a single-use
                                code that expires after 60 seconds, works only for the product it was issued for, and is
                                stored only as a hash. Session identifiers never appear in URLs.
                            </p>
                            <p>
                                Every form is protected against cross-site request forgery, and pages send headers that
                                prevent other sites from framing them.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'disclosure',
                    title: 'Reporting a vulnerability',
                    body: (
                        <>
                            <p>
                                If you find a security problem, please report it privately. Don’t open a public issue,
                                pull request or discussion, and don’t include real people’s data in your report.
                            </p>
                            <p>
                                Use GitHub’s private vulnerability reporting:{' '}
                                <a href={REPORT_VULNERABILITY}>report a vulnerability</a> from the repository’s Security
                                tab. The <a href={SECURITY_POLICY}>security policy (SECURITY.md)</a> explains what to
                                include, what is in scope, and how reports are handled.
                            </p>
                            <p>
                                Only test against an installation you run yourself. Testing the hosted service isn’t
                                permitted by the <Link href={legal.terms.path}>Terms of Service</Link>.
                            </p>
                        </>
                    ),
                },
                {
                    id: 'open-source-review',
                    title: 'Open-source security review',
                    body: (
                        <p>
                            CareerDocket’s code is public, so anyone can review how it handles data. Changes are made
                            through pull requests that run the automated checks below and are reviewed by a maintainer
                            before they merge, with automated code review as an extra check. Security fixes are prepared
                            privately and released as soon as they are fixed and reviewed.
                        </p>
                    ),
                },
                {
                    id: 'automated-checks',
                    title: 'Automated dependency and security checks',
                    body: (
                        <ul>
                            <li>Rust dependencies are checked for known security advisories, licences and sources.</li>
                            <li>
                                npm dependencies are audited for known high-severity advisories and checked for
                                licences.
                            </li>
                            <li>Pull requests are checked for newly introduced vulnerable dependencies.</li>
                            <li>The repository’s history is scanned for accidentally committed secrets.</li>
                            <li>Dependabot proposes dependency updates, including security updates.</li>
                            <li>
                                The full test suite, including the cross-account isolation tests, runs on every pull
                                request.
                            </li>
                        </ul>
                    ),
                },
                {
                    id: 'limits',
                    title: 'What we don’t claim',
                    body: (
                        <p>
                            CareerDocket has no security certifications and has not had an independent security audit.
                            No software is free of vulnerabilities. This page describes how the software is designed and
                            checked, not a guarantee. For how information is handled, read the{' '}
                            <Link href={legal.privacy.path}>Privacy Policy</Link>.
                        </p>
                    ),
                },
            ]}
        />
    );
}
