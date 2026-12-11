import { Form, Link } from '@inertiajs/react';

import { StatusBadge } from '@/components/StatusBadge';
import {
    Button,
    Cell,
    Checkbox,
    EmptyState,
    LinkButton,
    PageHeader,
    Pagination,
    SelectField,
    Table,
    TextField,
} from '@/components/ui';
import { formatDate } from '@/lib/format';
import { applicationStatuses } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Application, Choice, Paginator } from '@/types';

interface Props {
    applications: Paginator<Application>;
    filters: Record<string, string | number | boolean | null>;
    employers: Choice[];
    campaigns: Choice[];
}

export default function Index({ applications, filters, employers, campaigns }: Props) {
    const value = (key: string) => (filters[key] === null || filters[key] === undefined ? '' : String(filters[key]));

    return (
        <AppLayout title="Applications">
            <PageHeader
                title="Applications"
                description={`${applications.total} matching applications.`}
                actions={
                    <>
                        <LinkButton href="/applications/create" variant="primary">
                            Record an application
                        </LinkButton>
                        <a
                            href="/applications/export?format=csv"
                            className="rounded-md border border-slate-300 px-3.5 py-2 text-sm font-medium dark:border-slate-600"
                        >
                            Export CSV
                        </a>
                        <a
                            href="/applications/export?format=xlsx"
                            className="rounded-md border border-slate-300 px-3.5 py-2 text-sm font-medium dark:border-slate-600"
                        >
                            Export Excel
                        </a>
                    </>
                }
            />
            <Form action="/applications" method="get" className="mb-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                <TextField
                    label="Search"
                    name="search"
                    type="search"
                    hint="Job title, employer, description or notes."
                    defaultValue={value('search')}
                />
                <SelectField
                    label="Status"
                    name="status"
                    options={applicationStatuses}
                    placeholder="Any status"
                    defaultValue={value('status')}
                />
                <SelectField
                    label="Employer"
                    name="employer_id"
                    options={employers}
                    placeholder="Any employer"
                    defaultValue={value('employer_id')}
                />
                <SelectField
                    label="Campaign"
                    name="campaign_id"
                    options={campaigns}
                    placeholder="Any campaign"
                    defaultValue={value('campaign_id')}
                />
                <TextField label="Submitted from" name="from" type="date" defaultValue={value('from')} />
                <TextField label="Submitted to" name="to" type="date" defaultValue={value('to')} />
                <SelectField
                    label="Sort"
                    name="sort"
                    options={{ newest: 'Newest submitted', oldest: 'Oldest submitted', updated: 'Recently updated' }}
                    defaultValue={value('sort') || 'newest'}
                />
                <div className="flex flex-col justify-end gap-3">
                    <Checkbox label="Only open applications" name="open" defaultChecked={filters.open === true} />
                    <div className="flex gap-2">
                        <Button variant="secondary">Filter</Button>
                        <Link href="/applications" className="px-2 py-2 text-sm underline">
                            Reset
                        </Link>
                    </div>
                </div>
            </Form>
            {applications.data.length === 0 ? (
                <EmptyState
                    title="No applications found"
                    action={<LinkButton href="/applications/create">Record an application</LinkButton>}
                />
            ) : (
                <>
                    <Table
                        caption="Applications"
                        headers={['Position', 'Employer', 'Submitted', 'Status', 'Campaign', 'Follow up']}
                    >
                        {applications.data.map((application) => (
                            <tr key={application.id}>
                                <Cell>
                                    <Link
                                        href={`/applications/${application.id}`}
                                        className="font-medium underline-offset-2 hover:underline"
                                    >
                                        {application.opportunity?.title}
                                    </Link>
                                </Cell>
                                <Cell>{application.employer?.name}</Cell>
                                <Cell>{formatDate(application.submitted_on)}</Cell>
                                <Cell>
                                    <StatusBadge status={application.status} />
                                </Cell>
                                <Cell>{application.campaign?.name ?? '—'}</Cell>
                                <Cell>{formatDate(application.follow_up_on)}</Cell>
                            </tr>
                        ))}
                    </Table>
                    <Pagination links={applications.links} />
                </>
            )}
        </AppLayout>
    );
}
