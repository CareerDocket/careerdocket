import { Form } from '@inertiajs/react';

import { Button, Card, Checkbox, LinkButton, PageHeader, SelectField, TextArea, TextField } from '@/components/ui';
import { applicationMethods, applicationStatuses } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Choice } from '@/types';

interface Props {
    opportunityId: string | null;
    campaignId: string | null;
    today: string;
    opportunities: Choice[];
    campaigns: Choice[];
}

export default function Create({ opportunityId, campaignId, today, opportunities, campaigns }: Props) {
    if (opportunities.length === 0) {
        return (
            <AppLayout title="Record an application">
                <PageHeader title="Record an application" />
                <Card>
                    <p className="mb-4 text-sm">Applications belong to an opportunity. Save the opportunity first.</p>
                    <LinkButton href="/opportunities/create" variant="primary">
                        Save an opportunity
                    </LinkButton>
                </Card>
            </AppLayout>
        );
    }

    return (
        <AppLayout title="Record an application">
            <PageHeader
                title="Record an application"
                description="Only the opportunity and submission date are needed. You can add the rest later."
            />
            <Form action="/applications" method="post">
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
                                    defaultValue={opportunityId ? String(opportunityId) : ''}
                                    error={errors.opportunity_id}
                                />
                            </div>
                            <TextField
                                label="Date submitted"
                                name="submitted_on"
                                type="date"
                                defaultValue={today}
                                max={today}
                                error={errors.submitted_on}
                            />
                            <SelectField
                                label="Status"
                                name="status"
                                options={applicationStatuses}
                                defaultValue="applied"
                                error={errors.status}
                            />
                            <SelectField
                                label="How you applied"
                                name="method"
                                options={applicationMethods}
                                defaultValue="company_website"
                                error={errors.method}
                            />
                            <SelectField
                                label="Campaign"
                                name="campaign_id"
                                options={campaigns}
                                placeholder="Same as the opportunity"
                                defaultValue={campaignId ? String(campaignId) : ''}
                                error={errors.campaign_id}
                            />
                            <TextField label="Referral source" name="referral_source" error={errors.referral_source} />
                            <TextField
                                label="Expected response by"
                                name="expected_response_on"
                                type="date"
                                error={errors.expected_response_on}
                            />
                            <TextField
                                label="Resume version submitted"
                                name="resume_version"
                                hint="For example, “Resume v3 – IT support”."
                                error={errors.resume_version}
                            />
                            <TextField
                                label="Cover letter version submitted"
                                name="cover_letter_version"
                                error={errors.cover_letter_version}
                            />
                            <TextField
                                label="Follow up on"
                                name="follow_up_on"
                                type="date"
                                hint="Leave blank to use your default follow-up interval."
                                error={errors.follow_up_on}
                            />
                            <div className="sm:col-span-2">
                                <TextArea label="Notes" name="notes" error={errors.notes} />
                            </div>
                            <Checkbox label="Remind me to follow up" name="reminders_enabled" defaultChecked />
                        </div>
                        <div className="mt-6 flex gap-2">
                            <Button disabled={processing}>Record application</Button>
                            <LinkButton href="/applications">Cancel</LinkButton>
                        </div>
                    </Card>
                )}
            </Form>
        </AppLayout>
    );
}
