import { Link } from '@inertiajs/react';

import { Badge, Cell, EmptyState, LinkButton, PageHeader, Table } from '@/components/ui';
import { formatDate } from '@/lib/format';
import { campaignStatuses, label } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Campaign } from '@/types';

export default function Index({ campaigns, counts }: { campaigns: Campaign[]; counts: Record<string, number> }) {
    return (
        <AppLayout title="Campaigns">
            <PageHeader
                title="Job search campaigns"
                description="Group opportunities and applications into searches, such as a quarter's search or a vocational rehabilitation plan."
                actions={
                    <LinkButton href="/campaigns/create" variant="primary">
                        New campaign
                    </LinkButton>
                }
            />
            {campaigns.length === 0 ? (
                <EmptyState title="No campaigns yet">
                    Campaigns are optional. Applications don’t need to belong to one.
                </EmptyState>
            ) : (
                <Table caption="Campaigns" headers={['Campaign', 'Status', 'Dates', 'Applications', 'Target']}>
                    {campaigns.map((campaign) => (
                        <tr key={campaign.id}>
                            <Cell>
                                <Link
                                    href={`/campaigns/${campaign.id}`}
                                    className="font-medium underline-offset-2 hover:underline"
                                >
                                    {campaign.name}
                                </Link>
                            </Cell>
                            <Cell>
                                <Badge tone={campaign.status === 'active' ? 'good' : 'neutral'}>
                                    {label(campaignStatuses, campaign.status)}
                                </Badge>
                            </Cell>
                            <Cell>
                                {formatDate(campaign.starts_on)} –{' '}
                                {campaign.ends_on ? formatDate(campaign.ends_on) : 'ongoing'}
                            </Cell>
                            <Cell className="tabular-nums">{counts[campaign.id] ?? 0}</Cell>
                            <Cell className="tabular-nums">{campaign.target_application_count ?? '—'}</Cell>
                        </tr>
                    ))}
                </Table>
            )}
        </AppLayout>
    );
}
