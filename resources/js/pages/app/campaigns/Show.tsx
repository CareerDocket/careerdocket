import { ResponsivenessSummary, SummaryCharts } from '@/components/Metrics';
import { Card, DeleteButton, DescriptionList, LinkButton, PageHeader } from '@/components/ui';
import { formatDate } from '@/lib/format';
import { campaignStatuses, label } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Campaign, Summary } from '@/types';

export default function Show({ campaign, summary }: { campaign: Campaign; summary: Summary }) {
    return (
        <AppLayout title={campaign.name}>
            <PageHeader
                title={campaign.name}
                description={campaign.description ?? undefined}
                actions={
                    <>
                        <LinkButton href={`/applications?campaign_id=${campaign.id}`}>Applications</LinkButton>
                        <LinkButton
                            href={`/reports/view?kind=campaign_summary&campaign_id=${campaign.id}&from=${campaign.starts_on}${campaign.ends_on ? `&to=${campaign.ends_on}` : ''}`}
                        >
                            Campaign report
                        </LinkButton>
                        <LinkButton href={`/campaigns/${campaign.id}/edit`}>Edit</LinkButton>
                        <DeleteButton
                            href={`/campaigns/${campaign.id}`}
                            confirm="Delete this campaign? Its applications and opportunities are kept, without a campaign."
                        />
                    </>
                }
            />
            <div className="flex flex-col gap-6">
                <Card title="Details">
                    <DescriptionList
                        items={[
                            ['Status', label(campaignStatuses, campaign.status)],
                            [
                                'Dates',
                                `${formatDate(campaign.starts_on)} – ${campaign.ends_on ? formatDate(campaign.ends_on) : 'ongoing'}`,
                            ],
                            [
                                'Application target',
                                campaign.target_application_count !== null
                                    ? `${summary.applications_submitted} of ${campaign.target_application_count}`
                                    : null,
                            ],
                            [
                                'Interview target',
                                campaign.target_interview_count !== null
                                    ? `${summary.interviews_invited} of ${campaign.target_interview_count}`
                                    : null,
                            ],
                            ['Goals', campaign.goals],
                            ['Notes', campaign.notes],
                        ]}
                    />
                </Card>
                <ResponsivenessSummary summary={summary} />
                <SummaryCharts summary={summary} />
            </div>
        </AppLayout>
    );
}
