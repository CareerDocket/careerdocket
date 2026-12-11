import { Form, Link } from '@inertiajs/react';

import {
    Badge,
    Button,
    Cell,
    EmptyState,
    LinkButton,
    PageHeader,
    Pagination,
    SelectField,
    Table,
    TextField,
} from '@/components/ui';
import { formatDate } from '@/lib/format';
import { discoveryChannels, label, pursuitStatuses, workplaceArrangements } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Choice, Opportunity, Paginator } from '@/types';

interface Props {
    opportunities: Paginator<Opportunity>;
    filters: Record<string, string | number | null>;
    employers: Choice[];
    campaigns: Choice[];
}

export default function Index({ opportunities, filters, employers, campaigns }: Props) {
    const value = (key: string) => (filters[key] === null || filters[key] === undefined ? '' : String(filters[key]));

    return (
        <AppLayout title="Opportunities">
            <PageHeader
                title="Opportunities"
                description="Job postings and referrals you've found, whether or not you apply. Recording opportunities you don't pursue documents unsuitable referrals and barriers."
                actions={
                    <LinkButton href="/opportunities/create" variant="primary">
                        Save an opportunity
                    </LinkButton>
                }
            />
            <Form action="/opportunities" method="get" className="mb-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-5">
                <TextField label="Search" name="search" type="search" defaultValue={value('search')} />
                <SelectField
                    label="Decision"
                    name="pursuit_status"
                    options={pursuitStatuses}
                    placeholder="Any"
                    defaultValue={value('pursuit_status')}
                />
                <SelectField
                    label="Source"
                    name="discovery_channel"
                    options={discoveryChannels}
                    placeholder="Any"
                    defaultValue={value('discovery_channel')}
                />
                <SelectField
                    label="Employer"
                    name="employer_id"
                    options={employers}
                    placeholder="Any"
                    defaultValue={value('employer_id')}
                />
                <SelectField
                    label="Campaign"
                    name="campaign_id"
                    options={campaigns}
                    placeholder="Any"
                    defaultValue={value('campaign_id')}
                />
                <div className="flex items-end gap-2">
                    <Button variant="secondary">Filter</Button>
                    <Link href="/opportunities" className="px-2 py-2 text-sm underline">
                        Reset
                    </Link>
                </div>
            </Form>
            {opportunities.data.length === 0 ? (
                <EmptyState title="No opportunities found" />
            ) : (
                <>
                    <Table
                        caption="Opportunities"
                        headers={[
                            'Position',
                            'Employer',
                            'Discovered',
                            'Source',
                            'Workplace',
                            'Decision',
                            'Applications',
                        ]}
                    >
                        {opportunities.data.map((opportunity) => (
                            <tr key={opportunity.id}>
                                <Cell>
                                    <Link
                                        href={`/opportunities/${opportunity.id}`}
                                        className="font-medium underline-offset-2 hover:underline"
                                    >
                                        {opportunity.title}
                                    </Link>
                                </Cell>
                                <Cell>{opportunity.employer?.name}</Cell>
                                <Cell>{formatDate(opportunity.discovered_on)}</Cell>
                                <Cell>{label(discoveryChannels, opportunity.discovery_channel)}</Cell>
                                <Cell>{label(workplaceArrangements, opportunity.workplace_arrangement)}</Cell>
                                <Cell>
                                    <Badge tone={opportunity.pursuit_status === 'not_pursuing' ? 'closed' : 'neutral'}>
                                        {label(pursuitStatuses, opportunity.pursuit_status)}
                                    </Badge>
                                </Cell>
                                <Cell className="tabular-nums">{opportunity.applications_count ?? 0}</Cell>
                            </tr>
                        ))}
                    </Table>
                    <Pagination links={opportunities.links} />
                </>
            )}
        </AppLayout>
    );
}
