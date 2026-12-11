import { Form } from '@inertiajs/react';

import { StatusBadge } from '@/components/StatusBadge';
import { Button, Card, DeleteButton, LinkButton, PageHeader, SelectField, TextArea, TextField } from '@/components/ui';
import { referralSources, suitabilities } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Application, Choice, Referral } from '@/types';

interface Props {
    referral: Referral | null;
    applications?: Application[];
    defaults: { opportunity_id?: string | null; assistance_provider_id?: string | null };
    today: string;
    opportunities: Choice[];
    providers: Choice[];
}

export default function ReferralForm({
    referral,
    applications = [],
    defaults,
    today,
    opportunities,
    providers,
}: Props) {
    const title = referral ? 'Edit referral' : 'Record a referral';

    return (
        <AppLayout title={title}>
            <PageHeader
                title={title}
                actions={
                    referral && <DeleteButton href={`/referrals/${referral.id}`} confirm="Remove this referral?" />
                }
            />
            {opportunities.length === 0 ? (
                <Card>
                    <p className="mb-4 text-sm">Save the referred opportunity first, then record who referred it.</p>
                    <LinkButton href="/opportunities/create" variant="primary">
                        Save an opportunity
                    </LinkButton>
                </Card>
            ) : (
                <Form action={referral ? `/referrals/${referral.id}` : '/referrals'} method={referral ? 'put' : 'post'}>
                    {({ errors, processing }) => (
                        <Card>
                            <div className="grid gap-4 sm:grid-cols-2">
                                <div className="sm:col-span-2">
                                    <SelectField
                                        label="Opportunity"
                                        name="opportunity_id"
                                        required
                                        options={opportunities}
                                        placeholder="Choose an opportunity"
                                        defaultValue={String(referral?.opportunity_id ?? defaults.opportunity_id ?? '')}
                                        error={errors.opportunity_id}
                                    />
                                </div>
                                <SelectField
                                    label="Referred by"
                                    name="source"
                                    options={referralSources}
                                    defaultValue={referral?.source ?? 'agency'}
                                    error={errors.source}
                                />
                                <SelectField
                                    label="Organization"
                                    name="assistance_provider_id"
                                    options={providers}
                                    placeholder="None"
                                    defaultValue={String(
                                        referral?.assistance_provider_id ?? defaults.assistance_provider_id ?? '',
                                    )}
                                    error={errors.assistance_provider_id}
                                />
                                <TextField
                                    label="Representative"
                                    name="referring_representative"
                                    defaultValue={referral?.referring_representative ?? ''}
                                    error={errors.referring_representative}
                                />
                                <TextField
                                    label="Referral date"
                                    name="referred_on"
                                    type="date"
                                    required
                                    defaultValue={referral?.referred_on ?? today}
                                    error={errors.referred_on}
                                />
                                <SelectField
                                    label="Suitability"
                                    name="suitability"
                                    options={suitabilities}
                                    defaultValue={referral?.suitability ?? 'not_evaluated'}
                                    error={errors.suitability}
                                />
                                <div className="sm:col-span-2">
                                    <TextArea
                                        label="Reason for not applying"
                                        name="not_applied_reason"
                                        defaultValue={referral?.not_applied_reason ?? ''}
                                        error={errors.not_applied_reason}
                                    />
                                </div>
                                <div className="sm:col-span-2">
                                    <TextArea
                                        label="Notes"
                                        name="notes"
                                        defaultValue={referral?.notes ?? ''}
                                        error={errors.notes}
                                    />
                                </div>
                            </div>
                            {referral && (
                                <div className="mt-4 text-sm">
                                    <p className="font-medium">Outcome</p>
                                    {applications.length === 0 ? (
                                        <p className="text-slate-600 dark:text-slate-400">
                                            No application recorded for this opportunity.
                                        </p>
                                    ) : (
                                        <ul>
                                            {applications.map((application) => (
                                                <li key={application.id}>
                                                    Application {application.submitted_on ?? 'not yet submitted'}:{' '}
                                                    <StatusBadge status={application.status} />
                                                </li>
                                            ))}
                                        </ul>
                                    )}
                                </div>
                            )}
                            <div className="mt-6 flex gap-2">
                                <Button disabled={processing}>Save referral</Button>
                                <LinkButton href="/referrals">Cancel</LinkButton>
                            </div>
                        </Card>
                    )}
                </Form>
            )}
        </AppLayout>
    );
}
