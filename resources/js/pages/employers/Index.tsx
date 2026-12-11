import { Form, Link } from '@inertiajs/react';

import { Button, Cell, EmptyState, LinkButton, PageHeader, Pagination, Table, TextField } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Employer, Paginator } from '@/types';

export default function Index({
    employers,
    filters,
}: {
    employers: Paginator<Employer>;
    filters: { search: string | null };
}) {
    return (
        <AppLayout title="Employers">
            <PageHeader
                title="Employers"
                description="Your private directory of prospective employers. Nothing here is shared with other users."
                actions={
                    <LinkButton href="/employers/create" variant="primary">
                        Add employer
                    </LinkButton>
                }
            />
            <Form action="/employers" method="get" className="mb-4 flex max-w-lg items-end gap-2">
                <div className="grow">
                    <TextField
                        label="Search employers"
                        name="search"
                        type="search"
                        defaultValue={filters.search ?? ''}
                    />
                </div>
                <Button variant="secondary">Search</Button>
            </Form>
            {employers.data.length === 0 ? (
                <EmptyState title={filters.search ? 'No employers match your search' : 'No employers yet'} />
            ) : (
                <>
                    <Table caption="Employers" headers={['Employer', 'Industry', 'Headquarters', 'Contacts']}>
                        {employers.data.map((employer) => (
                            <tr key={employer.id}>
                                <Cell>
                                    <Link
                                        href={`/employers/${employer.id}`}
                                        className="font-medium underline-offset-2 hover:underline"
                                    >
                                        {employer.name}
                                    </Link>
                                </Cell>
                                <Cell>{employer.industry ?? '—'}</Cell>
                                <Cell>{employer.headquarters ?? '—'}</Cell>
                                <Cell className="tabular-nums">{employer.contacts_count ?? 0}</Cell>
                            </tr>
                        ))}
                    </Table>
                    <Pagination links={employers.links} />
                </>
            )}
        </AppLayout>
    );
}
