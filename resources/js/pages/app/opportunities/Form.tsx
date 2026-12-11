import { Form } from '@inertiajs/react';

import { Button, Card, LinkButton, PageHeader, SelectField, TextArea, TextField } from '@/components/ui';
import {
    discoveryChannels,
    employmentTypes,
    pursuitStatuses,
    requirementFields,
    requirementLevels,
    salaryIntervals,
    workplaceArrangements,
} from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Choice, Opportunity } from '@/types';

interface Props {
    opportunity: Opportunity | null;
    defaults: { employer_id?: string | null; campaign_id?: string | null };
    today: string;
    employers: Choice[];
    campaigns: Choice[];
}

export default function OpportunityForm({ opportunity, defaults, today, employers, campaigns }: Props) {
    const title = opportunity ? `Edit ${opportunity.title}` : 'Save an opportunity';
    const text = (key: keyof Opportunity) => (opportunity?.[key] as string | null | undefined) ?? '';

    if (employers.length === 0) {
        return (
            <AppLayout title={title}>
                <PageHeader title={title} />
                <Card>
                    <p className="mb-4 text-sm">Add the employer first, then save its opportunity.</p>
                    <LinkButton href="/employers/create" variant="primary">
                        Add an employer
                    </LinkButton>
                </Card>
            </AppLayout>
        );
    }

    return (
        <AppLayout title={title}>
            <PageHeader title={title} />
            <Form
                action={opportunity ? `/opportunities/${opportunity.id}` : '/opportunities'}
                method={opportunity ? 'put' : 'post'}
                className="flex flex-col gap-6"
            >
                {({ errors, processing }) => (
                    <>
                        <Card title="Position">
                            <div className="grid gap-4 sm:grid-cols-2">
                                <SelectField
                                    label="Employer"
                                    name="employer_id"
                                    required
                                    options={employers}
                                    placeholder="Choose an employer"
                                    defaultValue={String(opportunity?.employer_id ?? defaults.employer_id ?? '')}
                                    error={errors.employer_id}
                                />
                                <TextField
                                    label="Job title"
                                    name="title"
                                    required
                                    defaultValue={text('title')}
                                    error={errors.title}
                                />
                                <SelectField
                                    label="Campaign"
                                    name="campaign_id"
                                    options={campaigns}
                                    placeholder="None"
                                    defaultValue={String(opportunity?.campaign_id ?? defaults.campaign_id ?? '')}
                                    error={errors.campaign_id}
                                />
                                <SelectField
                                    label="Employment type"
                                    name="employment_type"
                                    options={employmentTypes}
                                    defaultValue={opportunity?.employment_type ?? 'full_time'}
                                    error={errors.employment_type}
                                />
                                <SelectField
                                    label="Workplace arrangement"
                                    name="workplace_arrangement"
                                    options={workplaceArrangements}
                                    defaultValue={opportunity?.workplace_arrangement ?? 'unspecified'}
                                    error={errors.workplace_arrangement}
                                />
                                <TextField
                                    label="Location"
                                    name="location"
                                    defaultValue={text('location')}
                                    error={errors.location}
                                />
                                <TextField
                                    label="Seniority"
                                    name="seniority"
                                    defaultValue={text('seniority')}
                                    error={errors.seniority}
                                />
                                <div className="sm:col-span-2">
                                    <TextArea
                                        label="Job description"
                                        name="description"
                                        rows={6}
                                        defaultValue={text('description')}
                                        error={errors.description}
                                    />
                                </div>
                            </div>
                        </Card>
                        <Card title="Posting and source">
                            <div className="grid gap-4 sm:grid-cols-2">
                                <TextField
                                    label="Posting URL"
                                    name="posting_url"
                                    type="url"
                                    defaultValue={text('posting_url')}
                                    error={errors.posting_url}
                                />
                                <TextField
                                    label="Requisition or posting ID"
                                    name="posting_reference"
                                    defaultValue={text('posting_reference')}
                                    error={errors.posting_reference}
                                />
                                <SelectField
                                    label="How you found it"
                                    name="discovery_channel"
                                    options={discoveryChannels}
                                    defaultValue={opportunity?.discovery_channel ?? 'independent'}
                                    error={errors.discovery_channel}
                                />
                                <TextField
                                    label="Job posting source"
                                    name="posting_source"
                                    hint="For example, a job board or company site."
                                    defaultValue={text('posting_source')}
                                    error={errors.posting_source}
                                />
                                <TextField
                                    label="Date discovered"
                                    name="discovered_on"
                                    type="date"
                                    required
                                    defaultValue={opportunity?.discovered_on ?? today}
                                    error={errors.discovered_on}
                                />
                                <TextField
                                    label="Date posted"
                                    name="posted_on"
                                    type="date"
                                    defaultValue={text('posted_on')}
                                    error={errors.posted_on}
                                />
                                <TextField
                                    label="Application deadline"
                                    name="deadline_on"
                                    type="date"
                                    defaultValue={text('deadline_on')}
                                    error={errors.deadline_on}
                                />
                            </div>
                        </Card>
                        <Card title="Compensation">
                            <div className="grid gap-4 sm:grid-cols-4">
                                <TextField
                                    label="Minimum"
                                    name="salary_min"
                                    inputMode="decimal"
                                    defaultValue={text('salary_min')}
                                    error={errors.salary_min}
                                />
                                <TextField
                                    label="Maximum"
                                    name="salary_max"
                                    inputMode="decimal"
                                    defaultValue={text('salary_max')}
                                    error={errors.salary_max}
                                />
                                <TextField
                                    label="Currency"
                                    name="salary_currency"
                                    maxLength={3}
                                    defaultValue={text('salary_currency')}
                                    error={errors.salary_currency}
                                />
                                <SelectField
                                    label="Interval"
                                    name="salary_interval"
                                    options={salaryIntervals}
                                    placeholder="—"
                                    defaultValue={text('salary_interval')}
                                    error={errors.salary_interval}
                                />
                            </div>
                        </Card>
                        <Card title="Requirements">
                            <p className="mb-4 text-sm text-slate-600 dark:text-slate-400">
                                Record what the posting asks for. Driving as part of the job is different from getting
                                to a fixed workplace.
                            </p>
                            <div className="grid gap-4 sm:grid-cols-2">
                                {requirementFields.map(([name, text, hint]) => (
                                    <SelectField
                                        key={name}
                                        label={text}
                                        hint={hint || undefined}
                                        name={name}
                                        options={requirementLevels}
                                        defaultValue={(opportunity?.[name] as string | undefined) ?? 'unknown'}
                                        error={errors[name]}
                                    />
                                ))}
                                <div className="sm:col-span-2">
                                    <TextArea
                                        label="Requirement details"
                                        name="requirement_details"
                                        defaultValue={text('requirement_details')}
                                        error={errors.requirement_details}
                                    />
                                </div>
                            </div>
                        </Card>
                        <Card title="Your decision">
                            <div className="grid gap-4 sm:grid-cols-2">
                                <SelectField
                                    label="Decision"
                                    name="pursuit_status"
                                    options={pursuitStatuses}
                                    defaultValue={opportunity?.pursuit_status ?? 'considering'}
                                    error={errors.pursuit_status}
                                />
                                <div className="sm:col-span-2">
                                    <TextArea
                                        label="Reason for not pursuing"
                                        name="not_pursuing_reason"
                                        hint="Required when you decide not to pursue it. Reports include this reason."
                                        defaultValue={text('not_pursuing_reason')}
                                        error={errors.not_pursuing_reason}
                                    />
                                </div>
                                <div className="sm:col-span-2">
                                    <TextArea
                                        label="Notes"
                                        name="notes"
                                        defaultValue={text('notes')}
                                        error={errors.notes}
                                    />
                                </div>
                            </div>
                        </Card>
                        <div className="flex gap-2">
                            <Button disabled={processing}>Save opportunity</Button>
                            <LinkButton href={opportunity ? `/opportunities/${opportunity.id}` : '/opportunities'}>
                                Cancel
                            </LinkButton>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
