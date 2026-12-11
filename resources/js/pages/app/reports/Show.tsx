import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { useAppearance } from '@/hooks/useAppearance';
import { days, formatDate, formatDateTime, percent, useTimezone } from '@/lib/format';
import {
    activityKinds,
    applicationMethods,
    applicationStatuses,
    discoveryChannels,
    interviewKinds,
    interviewStatuses,
    label,
    requirementBases,
    responseTypes,
    suitabilities,
} from '@/lib/labels';
import type { Rate, Summary } from '@/types';

interface Report {
    kind: string;
    title: string;
    generated_at: string;
    period: { from: string; to: string; cutoff: string; timezone: string };
    campaign: string | null;
    prepared_for: string | null;
    prepared_by: string | null;
    sections: string[];
    include_notes: boolean;
    redact_contacts: boolean;
    excluded_employers: number;
    excluded_providers: number;
    summary: Summary;
    applications: {
        id: string;
        employer: string;
        title: string;
        submitted_on: string | null;
        status: string;
        method: string;
        channel: string;
        days_to_first_acknowledgment: number | null;
        days_to_first_human_response: number | null;
        responsiveness: string;
        notes: string | null;
    }[];
    activity: {
        occurred_at: string;
        employer: string;
        title: string;
        kind: string;
        response_type: string;
        description: string | null;
    }[];
    interviews: {
        scheduled_at: string;
        timezone: string;
        employer: string;
        title: string;
        kind: string;
        stage: string | null;
        status: string;
        outcome: string | null;
    }[];
    barriers: {
        identified_on: string;
        category: string;
        subject: string;
        description: string;
        basis: string;
        source: string | null;
        prevented_application: boolean;
        prevented_interview: boolean;
        prevented_employment: boolean;
        resolved_on: string | null;
    }[];
    referrals: {
        referred_on: string;
        provider: string;
        representative: string | null;
        opportunity: string;
        suitability: string;
        applied: boolean;
        not_applied_reason: string | null;
    }[];
    not_pursued: { discovered_on: string; employer: string; title: string; reason: string | null }[];
}

function Section({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section className="mt-8">
            <h2 className="mb-3 border-b border-slate-300 pb-1 text-lg font-semibold">{title}</h2>
            {children}
        </section>
    );
}

function ReportTable({ caption, headers, rows }: { caption: string; headers: string[]; rows: ReactNode[][] }) {
    if (rows.length === 0) return <p className="text-sm">None recorded for this period.</p>;

    return (
        <table className="w-full border-collapse text-left text-xs">
            <caption className="sr-only">{caption}</caption>
            <thead>
                <tr className="border-b-2 border-slate-400">
                    {headers.map((header) => (
                        <th key={header} scope="col" className="px-2 py-1.5 font-semibold">
                            {header}
                        </th>
                    ))}
                </tr>
            </thead>
            <tbody>
                {rows.map((row, index) => (
                    <tr key={index} className="border-b border-slate-200 align-top">
                        {row.map((cell, cellIndex) => (
                            <td key={cellIndex} className="px-2 py-1.5">
                                {cell}
                            </td>
                        ))}
                    </tr>
                ))}
            </tbody>
        </table>
    );
}

const rate = (value: Rate, noun: string) =>
    `${percent(value.percent)} (${value.numerator} of ${value.denominator} ${noun})`;

export default function Show({ report }: { report: Report }) {
    const timezone = useTimezone();
    const { summary } = report;
    const has = (section: string) => report.sections.includes(section);
    useAppearance('light');

    return (
        <>
            <Head title={report.title} />
            <div className="bg-white text-slate-900 print:bg-white">
                <div className="mx-auto max-w-5xl px-6 py-8 print:max-w-none print:p-0">
                    <nav className="mb-6 flex flex-wrap gap-3 text-sm print:hidden">
                        <Link href="/reports" className="underline">
                            ← Change report options
                        </Link>
                        <button
                            type="button"
                            onClick={() => window.print()}
                            className="rounded-md bg-brand-700 px-3 py-1.5 font-medium text-white"
                        >
                            Print or save as PDF
                        </button>
                    </nav>

                    <header className="border-b-2 border-slate-800 pb-4">
                        <p className="text-sm font-semibold tracking-wide text-brand-700 uppercase">CareerDocket</p>
                        <h1 className="mt-1 text-2xl font-semibold">{report.title}</h1>
                        <dl className="mt-3 grid gap-x-6 gap-y-1 text-sm sm:grid-cols-2">
                            <div>
                                <dt className="inline font-medium">Reporting period: </dt>
                                <dd className="inline">
                                    {formatDate(report.period.from)} – {formatDate(report.period.to)}
                                </dd>
                            </div>
                            <div>
                                <dt className="inline font-medium">Reporting cutoff: </dt>
                                <dd className="inline">{formatDateTime(report.period.cutoff, timezone)}</dd>
                            </div>
                            <div>
                                <dt className="inline font-medium">Generated: </dt>
                                <dd className="inline">{formatDateTime(report.generated_at, timezone)}</dd>
                            </div>
                            {report.campaign && (
                                <div>
                                    <dt className="inline font-medium">Campaign: </dt>
                                    <dd className="inline">{report.campaign}</dd>
                                </div>
                            )}
                            {report.prepared_by && (
                                <div>
                                    <dt className="inline font-medium">Prepared by: </dt>
                                    <dd className="inline">{report.prepared_by}</dd>
                                </div>
                            )}
                            {report.prepared_for && (
                                <div>
                                    <dt className="inline font-medium">Prepared for: </dt>
                                    <dd className="inline">{report.prepared_for}</dd>
                                </div>
                            )}
                        </dl>
                        {(report.excluded_employers > 0 || report.excluded_providers > 0) && (
                            <p className="mt-2 text-xs">
                                The author excluded {report.excluded_employers} employer(s) and{' '}
                                {report.excluded_providers} referral source(s) from this report.
                            </p>
                        )}
                    </header>

                    {has('summary') && (
                        <Section title="Summary">
                            <ReportTable
                                caption="Summary metrics"
                                headers={['Measure', 'Value']}
                                rows={[
                                    ['Opportunities identified', summary.opportunities_identified],
                                    ['Opportunities not pursued', summary.opportunities_not_pursued],
                                    ['Applications submitted', summary.applications_submitted],
                                    ['Applications with an acknowledgment (automated or human)', summary.acknowledged],
                                    ['Applications with a human employer response', summary.human_responses],
                                    ['Applications with an interview invitation', summary.interviews_invited],
                                    ['Applications with a completed interview', summary.interviews_completed],
                                    ['Rejections recorded', summary.rejections],
                                    ['Offers recorded', summary.offers],
                                    [
                                        'Agency and other referrals',
                                        `${summary.referrals} (${summary.referred_opportunities} distinct opportunities)`,
                                    ],
                                    ['Barriers preventing an application', summary.barriers_preventing_application],
                                ]}
                            />
                        </Section>
                    )}

                    {has('responsiveness') && (
                        <Section title="Employer responsiveness">
                            <ReportTable
                                caption="Employer responsiveness"
                                headers={['Measure', 'Value']}
                                rows={[
                                    [
                                        'Human response rate',
                                        rate(summary.human_response_rate, 'submitted applications'),
                                    ],
                                    [
                                        'Acknowledgment rate',
                                        rate(summary.acknowledgment_rate, 'submitted applications'),
                                    ],
                                    ['Interview rate', rate(summary.interview_rate, 'submitted applications')],
                                    ['Offer rate', rate(summary.offer_rate, 'submitted applications')],
                                    ['Automated acknowledgment only', summary.automated_only],
                                    [
                                        `Awaiting a response, within ${summary.threshold_days} days`,
                                        summary.awaiting_within_threshold,
                                    ],
                                    [
                                        `No human employer response recorded within ${summary.threshold_days} days`,
                                        summary.over_threshold_without_human_response,
                                    ],
                                    [
                                        'Closed without a recorded human response',
                                        summary.closed_without_meaningful_response,
                                    ],
                                    ...Object.entries(summary.no_human_response_after).map(
                                        ([tier, count]) =>
                                            [`No human response recorded after ${tier} days`, count] as ReactNode[],
                                    ),
                                    [
                                        'Time to first acknowledgment (median / average)',
                                        `${days(summary.time_to_first_acknowledgment.median_days)} / ${days(summary.time_to_first_acknowledgment.average_days)}`,
                                    ],
                                    [
                                        'Time to first human response (median / average)',
                                        `${days(summary.time_to_first_human_response.median_days)} / ${days(summary.time_to_first_human_response.average_days)}`,
                                    ],
                                ]}
                            />
                        </Section>
                    )}

                    {has('sources') && (
                        <Section title="Application sources">
                            <ReportTable
                                caption="Applications by source"
                                headers={['Source', 'Applications', 'Human responses', 'Interviews', 'Offers']}
                                rows={summary.sources.map((row) => [
                                    label(discoveryChannels, row.channel),
                                    row.applications,
                                    row.human_responses,
                                    row.interviews,
                                    row.offers,
                                ])}
                            />
                        </Section>
                    )}

                    {has('applications') && (
                        <Section title="Applications">
                            <ReportTable
                                caption="Applications submitted"
                                headers={[
                                    'Submitted',
                                    'Employer',
                                    'Position',
                                    'Method',
                                    'Status at cutoff',
                                    'First ack.',
                                    'First human response',
                                    'Responsiveness',
                                    ...(report.include_notes ? ['Notes'] : []),
                                ]}
                                rows={report.applications.map((row) => [
                                    formatDate(row.submitted_on),
                                    row.employer,
                                    row.title,
                                    label(applicationMethods, row.method),
                                    label(applicationStatuses, row.status),
                                    days(row.days_to_first_acknowledgment),
                                    days(row.days_to_first_human_response),
                                    row.responsiveness,
                                    ...(report.include_notes ? [row.notes ?? ''] : []),
                                ])}
                            />
                        </Section>
                    )}

                    {has('activity') && (
                        <Section title="Activity history">
                            <ReportTable
                                caption="Activity history"
                                headers={[
                                    'When',
                                    'Employer',
                                    'Position',
                                    'Activity',
                                    'Communication type',
                                    ...(report.include_notes ? ['Description'] : []),
                                ]}
                                rows={report.activity.map((row) => [
                                    formatDateTime(row.occurred_at, timezone),
                                    row.employer,
                                    row.title,
                                    label(activityKinds, row.kind),
                                    label(responseTypes, row.response_type),
                                    ...(report.include_notes ? [row.description ?? ''] : []),
                                ])}
                            />
                        </Section>
                    )}

                    {has('interviews') && (
                        <Section title="Interviews">
                            <ReportTable
                                caption="Interviews"
                                headers={['When', 'Employer', 'Position', 'Type', 'Stage', 'Status', 'Outcome']}
                                rows={report.interviews.map((row) => [
                                    formatDateTime(row.scheduled_at, row.timezone),
                                    row.employer,
                                    row.title,
                                    label(interviewKinds, row.kind),
                                    row.stage ?? '',
                                    label(interviewStatuses, row.status),
                                    row.outcome ?? '',
                                ])}
                            />
                        </Section>
                    )}

                    {has('barriers') && (
                        <Section title="Employment barriers">
                            <ReportTable
                                caption="Employment barriers"
                                headers={[
                                    'Identified',
                                    'Category',
                                    'Opportunity',
                                    'Description',
                                    'Basis',
                                    'Source',
                                    'Effect',
                                ]}
                                rows={report.barriers.map((row) => [
                                    formatDate(row.identified_on),
                                    row.category,
                                    row.subject,
                                    row.description,
                                    label(requirementBases, row.basis),
                                    row.source ?? '',
                                    [
                                        row.prevented_application && 'Prevented applying',
                                        row.prevented_interview && 'Prevented interview',
                                        row.prevented_employment && 'Prevented accepting employment',
                                        row.resolved_on && `Resolved ${formatDate(row.resolved_on)}`,
                                    ]
                                        .filter(Boolean)
                                        .join('; '),
                                ])}
                            />
                            <p className="mt-2 text-xs">
                                “Stated” barriers come from the posting or the employer; “inferred” barriers are the
                                author’s own observation.
                            </p>
                        </Section>
                    )}

                    {has('referrals') && (
                        <Section title="Referrals and employment assistance">
                            <ReportTable
                                caption="Referral effectiveness by provider"
                                headers={[
                                    'Provider',
                                    'Referrals',
                                    'Distinct opportunities',
                                    'Unsuitable',
                                    'Applied',
                                    'Interviews',
                                ]}
                                rows={summary.providers.map((row) => [
                                    row.provider,
                                    row.referrals,
                                    row.referred_opportunities,
                                    row.unsuitable,
                                    `${row.applications} (${percent(row.application_rate.percent)})`,
                                    row.interviews,
                                ])}
                            />
                            <div className="mt-4">
                                <ReportTable
                                    caption="Referrals"
                                    headers={[
                                        'Date',
                                        'From',
                                        'Opportunity',
                                        'Suitability',
                                        'Applied',
                                        'Reason not applied',
                                    ]}
                                    rows={report.referrals.map((row) => [
                                        formatDate(row.referred_on),
                                        row.representative ? `${row.provider} (${row.representative})` : row.provider,
                                        row.opportunity,
                                        label(suitabilities, row.suitability),
                                        row.applied ? 'Yes' : 'No',
                                        row.not_applied_reason ?? '',
                                    ])}
                                />
                            </div>
                        </Section>
                    )}

                    {has('not_pursued') && (
                        <Section title="Opportunities not pursued">
                            <ReportTable
                                caption="Opportunities not pursued"
                                headers={['Discovered', 'Employer', 'Position', 'Reason']}
                                rows={report.not_pursued.map((row) => [
                                    formatDate(row.discovered_on),
                                    row.employer,
                                    row.title,
                                    row.reason ?? '',
                                ])}
                            />
                        </Section>
                    )}

                    {has('definitions') && (
                        <Section title="Metric definitions">
                            <dl className="flex flex-col gap-2 text-xs">
                                {[
                                    [
                                        'Applications submitted',
                                        'Distinct applications with a submission date inside the reporting period, excluding applications still marked as interested or being prepared. This is the denominator of every rate.',
                                    ],
                                    [
                                        'Human response rate',
                                        'Submitted applications with at least one employer communication classified as human, recorded on or before the cutoff, divided by applications submitted. Several responses to one application count once.',
                                    ],
                                    [
                                        'Acknowledgment rate',
                                        'Submitted applications with at least one automated or human employer communication, divided by applications submitted.',
                                    ],
                                    [
                                        'Interview rate',
                                        'Submitted applications with at least one interview recorded (not canceled) or an interview invitation, divided by applications submitted. Completed interviews are reported separately.',
                                    ],
                                    [
                                        'Offer rate',
                                        'Submitted applications that reached an offer status or recorded an offer, divided by applications submitted.',
                                    ],
                                    [
                                        'Response threshold',
                                        `Applications without a human response are counted as awaiting until ${summary.threshold_days} days have passed since submission, then as exceeding the threshold. Silence is never counted as a rejection, and these figures make no claim about an employer’s intent.`,
                                    ],
                                    [
                                        'Time to response',
                                        'Days from the start of the submission date to the first qualifying communication. Average and median include only applications that received one.',
                                    ],
                                    [
                                        'Referral application rate',
                                        'Distinct referred opportunities with a submitted application, divided by distinct referred opportunities. Multiple referrals of one opportunity count once.',
                                    ],
                                    [
                                        'Barrier frequency',
                                        'Distinct opportunities affected by each barrier category, for barriers identified in the period.',
                                    ],
                                    [
                                        'Cutoff',
                                        'Records with an effective date after the cutoff are excluded, so a historical report is reproducible.',
                                    ],
                                ].map(([term, definition]) => (
                                    <div key={term}>
                                        <dt className="inline font-semibold">{term}: </dt>
                                        <dd className="inline">{definition}</dd>
                                    </div>
                                ))}
                            </dl>
                        </Section>
                    )}

                    <footer className="mt-10 border-t border-slate-300 pt-3 text-xs text-slate-600">
                        Generated with CareerDocket from records entered by the account holder. This is not an official
                        form and has not been reviewed or endorsed by any government agency or employer.
                    </footer>
                </div>
            </div>
        </>
    );
}
