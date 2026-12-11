import { Link } from '@inertiajs/react';

import { Badge, Card, Cell, DeleteButton, DescriptionList, LinkButton, PageHeader, Table } from '@/components/ui';
import { formatDate, money } from '@/lib/format';
import {
    applicationStatuses,
    discoveryChannels,
    employmentTypes,
    label,
    pursuitStatuses,
    requirementBases,
    requirementFields,
    requirementLevels,
    salaryIntervals,
    suitabilities,
    workplaceArrangements,
} from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Application, Barrier, Opportunity, Referral } from '@/types';

interface Props {
    opportunity: Opportunity;
    applications: Application[];
    referrals: Referral[];
    barriers: Barrier[];
}

export default function Show({ opportunity, applications, referrals, barriers }: Props) {
    const salary =
        opportunity.salary_min || opportunity.salary_max
            ? `${[money(opportunity.salary_min, opportunity.salary_currency), money(opportunity.salary_max, opportunity.salary_currency)].filter(Boolean).join(' – ')} ${opportunity.salary_interval ? label(salaryIntervals, opportunity.salary_interval) : ''}`
            : null;

    return (
        <AppLayout title={opportunity.title}>
            <PageHeader
                title={opportunity.title}
                description={`${opportunity.employer?.name ?? ''} · ${label(pursuitStatuses, opportunity.pursuit_status)}`}
                actions={
                    <>
                        <LinkButton href={`/applications/create?opportunity_id=${opportunity.id}`} variant="primary">
                            Record an application
                        </LinkButton>
                        <LinkButton href={`/referrals/create?opportunity_id=${opportunity.id}`}>
                            Record a referral
                        </LinkButton>
                        <LinkButton href={`/barriers/create?opportunity_id=${opportunity.id}`}>
                            Record a barrier
                        </LinkButton>
                        <LinkButton href={`/opportunities/${opportunity.id}/edit`}>Edit</LinkButton>
                        <DeleteButton
                            href={`/opportunities/${opportunity.id}`}
                            confirm="Delete this opportunity and its applications, referrals and barriers?"
                        />
                    </>
                }
            />
            <div className="flex flex-col gap-6">
                <Card title="Details">
                    <DescriptionList
                        items={[
                            [
                                'Employer',
                                opportunity.employer && (
                                    <Link href={`/employers/${opportunity.employer_id}`} className="underline">
                                        {opportunity.employer.name}
                                    </Link>
                                ),
                            ],
                            ['Campaign', opportunity.campaign?.name],
                            ['Employment type', label(employmentTypes, opportunity.employment_type)],
                            ['Workplace', label(workplaceArrangements, opportunity.workplace_arrangement)],
                            ['Location', opportunity.location],
                            ['Seniority', opportunity.seniority],
                            ['Compensation', salary],
                            ['How you found it', label(discoveryChannels, opportunity.discovery_channel)],
                            ['Posting source', opportunity.posting_source],
                            ['Posting ID', opportunity.posting_reference],
                            [
                                'Posting',
                                opportunity.posting_url && (
                                    <a
                                        href={opportunity.posting_url}
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        className="underline break-all"
                                    >
                                        {opportunity.posting_url}
                                    </a>
                                ),
                            ],
                            ['Discovered', formatDate(opportunity.discovered_on)],
                            ['Posted', formatDate(opportunity.posted_on)],
                            ['Deadline', formatDate(opportunity.deadline_on)],
                            ['Reason for not pursuing', opportunity.not_pursuing_reason],
                            ['Notes', opportunity.notes],
                        ]}
                    />
                </Card>
                <Card title="Requirements">
                    <DescriptionList
                        items={[
                            ...requirementFields.map(
                                ([name, text]) =>
                                    [text, label(requirementLevels, opportunity[name] as string)] as [string, string],
                            ),
                            ['Details', opportunity.requirement_details],
                        ]}
                    />
                </Card>
                {opportunity.description && (
                    <Card title="Job description">
                        <p className="text-sm whitespace-pre-line">{opportunity.description}</p>
                    </Card>
                )}
                <Card title="Applications">
                    {applications.length === 0 ? (
                        <p className="text-sm text-slate-600 dark:text-slate-400">
                            You haven't recorded an application for this opportunity.
                        </p>
                    ) : (
                        <Table caption="Applications" headers={['Submitted', 'Status']}>
                            {applications.map((application) => (
                                <tr key={application.id}>
                                    <Cell>
                                        <Link href={`/applications/${application.id}`} className="underline">
                                            {formatDate(application.submitted_on)}
                                        </Link>
                                    </Cell>
                                    <Cell>
                                        <Badge>{label(applicationStatuses, application.status)}</Badge>
                                    </Cell>
                                </tr>
                            ))}
                        </Table>
                    )}
                </Card>
                <Card title="Referrals">
                    {referrals.length === 0 ? (
                        <p className="text-sm text-slate-600 dark:text-slate-400">No referrals recorded.</p>
                    ) : (
                        <Table caption="Referrals" headers={['Date', 'From', 'Suitability', '']}>
                            {referrals.map((referral) => (
                                <tr key={referral.id}>
                                    <Cell>{formatDate(referral.referred_on)}</Cell>
                                    <Cell>
                                        {referral.assistance_provider?.organization_name ??
                                            referral.referring_representative ??
                                            '—'}
                                    </Cell>
                                    <Cell>{label(suitabilities, referral.suitability)}</Cell>
                                    <Cell>
                                        <Link href={`/referrals/${referral.id}/edit`} className="underline">
                                            Edit
                                        </Link>
                                    </Cell>
                                </tr>
                            ))}
                        </Table>
                    )}
                </Card>
                <Card title="Employment barriers">
                    {barriers.length === 0 ? (
                        <p className="text-sm text-slate-600 dark:text-slate-400">No barriers recorded.</p>
                    ) : (
                        <ul className="flex flex-col gap-3 text-sm">
                            {barriers.map((barrier) => (
                                <li key={barrier.id}>
                                    <p className="font-medium">{barrier.barrier_category?.name}</p>
                                    <p>{barrier.description}</p>
                                    <p className="text-slate-600 dark:text-slate-400">
                                        {formatDate(barrier.identified_on)} ·{' '}
                                        {label(requirementBases, barrier.requirement_basis)}
                                        {barrier.prevented_application && ' · Prevented applying'}
                                    </p>
                                </li>
                            ))}
                        </ul>
                    )}
                </Card>
            </div>
        </AppLayout>
    );
}
