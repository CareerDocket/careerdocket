import { Link } from '@inertiajs/react';

import { Card, Cell, EmptyState, LinkButton, PageHeader, Table } from '@/components/ui';
import { percent } from '@/lib/format';
import { label, providerKinds } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Provider, Summary } from '@/types';

export default function Index({
    providers,
    effectiveness,
}: {
    providers: Provider[];
    effectiveness: Summary['providers'];
}) {
    return (
        <AppLayout title="Employment assistance">
            <PageHeader
                title="Employment assistance"
                description="Document help you receive from agencies, counselors and programs. Recording an organization never gives it access to your account."
                actions={
                    <>
                        <LinkButton href="/referrals">Referrals</LinkButton>
                        <LinkButton href="/assistance-providers/create" variant="primary">
                            Add a provider
                        </LinkButton>
                    </>
                }
            />
            {providers.length === 0 ? (
                <EmptyState title="No assistance providers recorded" />
            ) : (
                <div className="flex flex-col gap-6">
                    <Table
                        caption="Assistance providers"
                        headers={['Organization', 'Type', 'Representative', 'Activities']}
                    >
                        {providers.map((provider) => (
                            <tr key={provider.id}>
                                <Cell>
                                    <Link
                                        href={`/assistance-providers/${provider.id}`}
                                        className="font-medium underline-offset-2 hover:underline"
                                    >
                                        {provider.organization_name}
                                    </Link>
                                    {provider.program_name && (
                                        <span className="block text-xs text-slate-600 dark:text-slate-400">
                                            {provider.program_name}
                                        </span>
                                    )}
                                </Cell>
                                <Cell>{label(providerKinds, provider.kind)}</Cell>
                                <Cell>{provider.representative_name ?? '—'}</Cell>
                                <Cell className="tabular-nums">{provider.activities_count ?? 0}</Cell>
                            </tr>
                        ))}
                    </Table>
                    <Card title="Referral effectiveness (all time)">
                        {effectiveness.length === 0 ? (
                            <p className="text-sm text-slate-600 dark:text-slate-400">No referrals recorded.</p>
                        ) : (
                            <Table
                                caption="Referral effectiveness by provider"
                                headers={[
                                    'Provider',
                                    'Referrals',
                                    'Distinct opportunities',
                                    'Unsuitable',
                                    'Applied',
                                    'Application rate',
                                    'Interviews',
                                    'Interview rate',
                                ]}
                            >
                                {effectiveness.map((row) => (
                                    <tr key={row.provider_id ?? 'none'}>
                                        <Cell>{row.provider}</Cell>
                                        <Cell className="tabular-nums">{row.referrals}</Cell>
                                        <Cell className="tabular-nums">{row.referred_opportunities}</Cell>
                                        <Cell className="tabular-nums">{row.unsuitable}</Cell>
                                        <Cell className="tabular-nums">{row.applications}</Cell>
                                        <Cell className="tabular-nums">{percent(row.application_rate.percent)}</Cell>
                                        <Cell className="tabular-nums">{row.interviews}</Cell>
                                        <Cell className="tabular-nums">{percent(row.interview_rate.percent)}</Cell>
                                    </tr>
                                ))}
                            </Table>
                        )}
                    </Card>
                </div>
            )}
        </AppLayout>
    );
}
