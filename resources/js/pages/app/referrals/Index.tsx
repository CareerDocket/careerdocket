import { Link } from '@inertiajs/react';

import { Cell, EmptyState, LinkButton, PageHeader, Pagination, Table } from '@/components/ui';
import { formatDate } from '@/lib/format';
import { label, referralSources, suitabilities } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Paginator, Referral } from '@/types';

export default function Index({ referrals }: { referrals: Paginator<Referral> }) {
    return (
        <AppLayout title="Referrals">
            <PageHeader
                title="Referrals"
                description="Each referral is recorded separately. Several referrals to the same opportunity never count as several applications."
                actions={
                    <LinkButton href="/referrals/create" variant="primary">
                        Record a referral
                    </LinkButton>
                }
            />
            {referrals.data.length === 0 ? (
                <EmptyState title="No referrals recorded" />
            ) : (
                <>
                    <Table
                        caption="Referrals"
                        headers={['Date', 'Opportunity', 'Source', 'Suitability', 'Applied', 'Reason not applied', '']}
                    >
                        {referrals.data.map((referral) => (
                            <tr key={referral.id}>
                                <Cell>{formatDate(referral.referred_on)}</Cell>
                                <Cell>
                                    <Link
                                        href={`/opportunities/${referral.opportunity_id}`}
                                        className="underline-offset-2 hover:underline"
                                    >
                                        {referral.opportunity?.title} — {referral.opportunity?.employer?.name}
                                    </Link>
                                </Cell>
                                <Cell>
                                    {referral.assistance_provider?.organization_name ??
                                        label(referralSources, referral.source)}
                                    {referral.referring_representative && (
                                        <span className="block text-xs text-slate-600 dark:text-slate-400">
                                            {referral.referring_representative}
                                        </span>
                                    )}
                                </Cell>
                                <Cell>{label(suitabilities, referral.suitability)}</Cell>
                                <Cell>
                                    {referral.opportunity?.applications?.some((a) => a.submitted_on) ? 'Yes' : 'No'}
                                </Cell>
                                <Cell>{referral.not_applied_reason ?? '—'}</Cell>
                                <Cell>
                                    <Link href={`/referrals/${referral.id}/edit`} className="underline">
                                        Edit
                                    </Link>
                                </Cell>
                            </tr>
                        ))}
                    </Table>
                    <Pagination links={referrals.links} />
                </>
            )}
        </AppLayout>
    );
}
