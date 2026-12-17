import { Form, usePage } from '@inertiajs/react';

import { Button, Card, TextField } from '@/components/ui';
import AccountsLayout from '@/layouts/AccountsLayout';
import { formatDateTime, useTimezone } from '@/lib/format';
import type { SharedProps } from '@/types';

interface Props {
    termsAcceptance: {
        current: boolean;
        version: string;
        privacyPolicyVersion: string;
        acceptedAt: string;
    } | null;
}

export default function Account({ termsAcceptance }: Props) {
    const { links, auth } = usePage<SharedProps>().props;
    const timezone = useTimezone();

    return (
        <AccountsLayout title="Your data and account">
            <p className="text-sm text-slate-700 dark:text-slate-300">
                You're signed in to Accounts as <strong>{auth.user?.email}</strong>. The data export and account
                deletion below apply to this account.
            </p>
            <Card title="Terms and privacy">
                <div className="space-y-2 text-sm text-slate-700 dark:text-slate-300">
                    {termsAcceptance ? (
                        <p>
                            You accepted version {termsAcceptance.version} of the Terms of Service on{' '}
                            {formatDateTime(termsAcceptance.acceptedAt, timezone)}, when you were shown version{' '}
                            {termsAcceptance.privacyPolicyVersion} of the Privacy Policy.
                        </p>
                    ) : (
                        <p>This account hasn’t accepted the Terms of Service yet.</p>
                    )}
                    {!termsAcceptance?.current && (
                        <p>
                            You’ll be asked to accept the current Terms of Service the next time you open the App. You
                            can export your data or delete your account without accepting them.
                        </p>
                    )}
                    <p className="flex flex-wrap gap-x-4">
                        <a href={links.terms} className="underline underline-offset-2">
                            Terms of Service
                        </a>
                        <a href={links.privacy} className="underline underline-offset-2">
                            Privacy Policy
                        </a>
                        <a href={links.security} className="underline underline-offset-2">
                            Security
                        </a>
                    </p>
                </div>
            </Card>
            <Card title="Export your data">
                <p className="mb-4 text-sm text-slate-700 dark:text-slate-300">
                    Download every record in your account as JSON, or your applications as a spreadsheet from the
                    CareerDocket app.
                </p>
                <div className="flex flex-wrap gap-2">
                    <a
                        href="/settings/export"
                        className="rounded-md border border-slate-300 px-3.5 py-2 text-sm font-medium dark:border-slate-600"
                    >
                        Download all data (JSON)
                    </a>
                    <a
                        href={links.applicationsCsv}
                        className="rounded-md border border-slate-300 px-3.5 py-2 text-sm font-medium dark:border-slate-600"
                    >
                        Applications (CSV)
                    </a>
                    <a
                        href={links.applicationsXlsx}
                        className="rounded-md border border-slate-300 px-3.5 py-2 text-sm font-medium dark:border-slate-600"
                    >
                        Applications (Excel)
                    </a>
                </div>
            </Card>
            <Card title="Delete your account">
                <p className="mb-4 text-sm text-slate-700 dark:text-slate-300">
                    Deleting your account immediately and permanently deletes your campaigns, employers, contacts,
                    opportunities, applications, activity history, interviews, assistance records, referrals, barriers
                    and reminders. Backups kept by the operator of this site expire according to their retention policy.
                    This can’t be undone.
                </p>
                <Form action="/settings/account" method="delete" className="flex max-w-md flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <TextField
                                label="Current password"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                                error={errors.password}
                            />
                            <TextField
                                label="Type DELETE to confirm"
                                name="confirmation"
                                required
                                autoComplete="off"
                                error={errors.confirmation}
                            />
                            <div>
                                <Button variant="danger" disabled={processing}>
                                    Permanently delete my account
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>
        </AccountsLayout>
    );
}
