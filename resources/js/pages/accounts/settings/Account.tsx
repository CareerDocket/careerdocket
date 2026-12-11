import { Form, usePage } from '@inertiajs/react';

import { Button, Card, TextField } from '@/components/ui';
import AccountsLayout from '@/layouts/AccountsLayout';
import type { SharedProps } from '@/types';

export default function Account() {
    const { links } = usePage<SharedProps>().props;

    return (
        <AccountsLayout title="Your data and account">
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
