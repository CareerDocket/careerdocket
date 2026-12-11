import { Card, Cell, LinkButton, PageHeader, Stat, Table } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';

interface Props {
    stats: {
        users: number;
        verifiedUsers: number;
        suspendedUsers: number;
        opportunities: number;
        applications: number;
    };
    health: { database: boolean; queued_jobs: number | null; failed_jobs: number | null };
    events: {
        id: number;
        event: string | null;
        description: string;
        causer_id: string | null;
        subject_id: string | null;
        created_at: string | null;
    }[];
}

export default function Overview({ stats, health, events }: Props) {
    return (
        <AdminLayout title="Administration">
            <PageHeader
                title="Administration"
                description="Aggregate platform information only. Administrators can't open users' employment records."
                actions={<LinkButton href="/admin/users">Manage accounts</LinkButton>}
            />
            <div className="flex flex-col gap-6">
                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-5">
                    <Stat label="Accounts" value={stats.users} />
                    <Stat label="Verified accounts" value={stats.verifiedUsers} />
                    <Stat label="Suspended accounts" value={stats.suspendedUsers} />
                    <Stat label="Opportunities (all users)" value={stats.opportunities} />
                    <Stat label="Applications (all users)" value={stats.applications} />
                </div>
                <Card title="System health">
                    <ul className="text-sm">
                        <li>Database: {health.database ? 'Reachable' : 'Unreachable'}</li>
                        <li>Queued jobs (database queue): {health.queued_jobs ?? 'Not available'}</li>
                        <li>Failed jobs: {health.failed_jobs ?? 'Not available'}</li>
                    </ul>
                </Card>
                <Card title="Recent security events">
                    <Table
                        caption="Recent security events"
                        headers={['When', 'Event', 'Description', 'By user', 'Affected user']}
                    >
                        {events.map((event) => (
                            <tr key={event.id}>
                                <Cell>{event.created_at}</Cell>
                                <Cell>{event.event}</Cell>
                                <Cell>{event.description}</Cell>
                                <Cell>{event.causer_id ?? '—'}</Cell>
                                <Cell>{event.subject_id ?? '—'}</Cell>
                            </tr>
                        ))}
                    </Table>
                </Card>
            </div>
        </AdminLayout>
    );
}
