import { Form, router } from '@inertiajs/react';

import { Badge, Button, Cell, PageHeader, Pagination, Table, TextField } from '@/components/ui';
import { formatDateTime } from '@/lib/format';
import AdminLayout from '@/layouts/AdminLayout';
import type { Paginator } from '@/types';

interface Account {
    id: string;
    name: string;
    email: string;
    verified: boolean;
    suspended: boolean;
    created_at: string;
}

export default function Users({ users, filters }: { users: Paginator<Account>; filters: { search: string | null } }) {
    return (
        <AdminLayout title="Accounts">
            <PageHeader
                title="Accounts"
                description="Suspend or reinstate accounts. Every change is recorded in the security log."
            />
            <Form action="/admin/users" method="get" className="mb-4 flex max-w-lg items-end gap-2">
                <div className="grow">
                    <TextField
                        label="Search accounts"
                        name="search"
                        type="search"
                        defaultValue={filters.search ?? ''}
                    />
                </div>
                <Button variant="secondary">Search</Button>
            </Form>
            <Table caption="Accounts" headers={['ID', 'Name', 'Email', 'Status', 'Registered', '']}>
                {users.data.map((user) => (
                    <tr key={user.id}>
                        <Cell>{user.id}</Cell>
                        <Cell>{user.name}</Cell>
                        <Cell>{user.email}</Cell>
                        <Cell>
                            {user.suspended ? (
                                <Badge tone="warning">Suspended</Badge>
                            ) : user.verified ? (
                                <Badge tone="good">Active</Badge>
                            ) : (
                                <Badge>Unverified</Badge>
                            )}
                        </Cell>
                        <Cell>{formatDateTime(user.created_at, 'UTC')}</Cell>
                        <Cell>
                            {user.suspended ? (
                                <Button
                                    type="button"
                                    variant="secondary"
                                    onClick={() =>
                                        router.delete(`/admin/users/${user.id}/suspension`, { preserveScroll: true })
                                    }
                                >
                                    Reinstate
                                </Button>
                            ) : (
                                <Button
                                    type="button"
                                    variant="danger"
                                    onClick={() =>
                                        window.confirm(`Suspend ${user.email}?`) &&
                                        router.post(`/admin/users/${user.id}/suspension`, {}, { preserveScroll: true })
                                    }
                                >
                                    Suspend
                                </Button>
                            )}
                        </Cell>
                    </tr>
                ))}
            </Table>
            <Pagination links={users.links} />
        </AdminLayout>
    );
}
