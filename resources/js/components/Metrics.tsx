import { BarChart } from '@/components/BarChart';
import { Card, Stat } from '@/components/ui';
import { days, percent } from '@/lib/format';
import { applicationStatuses, discoveryChannels, label } from '@/lib/labels';
import type { Rate, Summary } from '@/types';

export function RateStat({ title, rate, noun }: { title: string; rate: Rate; noun: string }) {
    return (
        <Stat label={title} value={percent(rate.percent)} detail={`${rate.numerator} of ${rate.denominator} ${noun}`} />
    );
}

/** The headline responsiveness metrics, each stating its denominator. */
export function ResponsivenessSummary({ summary }: { summary: Summary }) {
    const tiers = Object.entries(summary.no_human_response_after);

    return (
        <>
            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <Stat
                    label="Applications submitted"
                    value={summary.applications_submitted}
                    detail="In the selected period"
                />
                <RateStat
                    title="Human response rate"
                    rate={summary.human_response_rate}
                    noun="submitted applications"
                />
                <RateStat
                    title="Acknowledgment rate"
                    rate={summary.acknowledgment_rate}
                    noun="submitted applications"
                />
                <RateStat title="Interview rate" rate={summary.interview_rate} noun="submitted applications" />
                <Stat label="Automated acknowledgment only" value={summary.automated_only} />
                <Stat
                    label="Awaiting a response"
                    value={summary.awaiting_within_threshold}
                    detail={`Within the ${summary.threshold_days}-day threshold`}
                />
                <Stat
                    label="No human response past threshold"
                    value={summary.over_threshold_without_human_response}
                    detail={`No human employer response recorded within ${summary.threshold_days} days`}
                />
                <Stat label="Closed without a human response" value={summary.closed_without_meaningful_response} />
                <Stat
                    label="Interviews completed"
                    value={summary.interviews_completed}
                    detail="Applications with a completed interview"
                />
                <Stat label="Rejections" value={summary.rejections} />
                <Stat label="Offers" value={summary.offers} />
                <Stat
                    label="Median time to first human response"
                    value={days(summary.time_to_first_human_response.median_days)}
                    detail={`Average ${days(summary.time_to_first_human_response.average_days)}, from ${summary.time_to_first_human_response.count} responses`}
                />
            </div>
            {tiers.length > 0 && (
                <p className="mt-3 text-sm text-slate-600 dark:text-slate-400">
                    Without a recorded human response:{' '}
                    {tiers.map(([tier, count]) => `${count} after ${tier} days`).join(' · ')}.
                </p>
            )}
        </>
    );
}

export function SummaryCharts({ summary }: { summary: Summary }) {
    return (
        <div className="grid gap-6 lg:grid-cols-2">
            <Card title="Applications submitted by week">
                <BarChart
                    title="Applications submitted by week"
                    rows={summary.applications_by_week.map((row) => ({
                        label: `Week of ${row.label}`,
                        value: row.count,
                    }))}
                />
            </Card>
            <Card title="Status distribution">
                <BarChart
                    title="Applications by status at the end of the period"
                    rows={summary.status_distribution.map((row) => ({
                        label: label(applicationStatuses, row.key),
                        value: row.count,
                    }))}
                />
            </Card>
            <Card title="Employer responsiveness">
                <BarChart
                    title="Employer responsiveness"
                    rows={[
                        { label: 'Human response', value: summary.human_responses },
                        { label: 'Automated only', value: summary.automated_only },
                        { label: 'Awaiting (within threshold)', value: summary.awaiting_within_threshold },
                        {
                            label: 'Past threshold, no human response',
                            value: summary.over_threshold_without_human_response,
                        },
                        { label: 'Closed without human response', value: summary.closed_without_meaningful_response },
                    ]}
                />
            </Card>
            <Card title="Applications by source">
                <BarChart
                    title="Applications by how the opportunity was found"
                    rows={summary.sources.map((row) => ({
                        label: label(discoveryChannels, row.channel),
                        value: row.applications,
                    }))}
                />
            </Card>
            <Card title="Interview conversion">
                <BarChart
                    title="Interview conversion"
                    rows={[
                        { label: 'Submitted', value: summary.applications_submitted },
                        { label: 'Human response', value: summary.human_responses },
                        { label: 'Interview invited', value: summary.interviews_invited },
                        { label: 'Interview completed', value: summary.interviews_completed },
                        { label: 'Offer', value: summary.offers },
                    ]}
                />
            </Card>
            <Card title="Employment barriers">
                <BarChart
                    title="Distinct opportunities affected by each barrier category"
                    rows={summary.barriers.map((row) => ({ label: row.label, value: row.count }))}
                />
            </Card>
            <Card title="Agency referral outcomes">
                <BarChart
                    title="Referred opportunities that led to applications, by provider"
                    rows={summary.providers.map((row) => ({ label: row.provider, value: row.applications }))}
                />
                <p className="mt-2 text-xs text-slate-600 dark:text-slate-400">
                    Bars show referred opportunities you applied to. {summary.referred_opportunities} distinct
                    opportunities were referred; referral application rate{' '}
                    {percent(summary.referral_application_rate.percent)}.
                </p>
            </Card>
            <Card title="Response times">
                <BarChart
                    title="Median days to first response"
                    unit=" days"
                    rows={[
                        { label: 'First acknowledgment', value: summary.time_to_first_acknowledgment.median_days ?? 0 },
                        { label: 'First human response', value: summary.time_to_first_human_response.median_days ?? 0 },
                        { label: 'First interview', value: summary.time_to_first_interview.median_days ?? 0 },
                    ].filter((row) => row.value > 0)}
                />
            </Card>
        </div>
    );
}
