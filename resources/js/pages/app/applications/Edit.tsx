import { Form } from '@inertiajs/react';

import { Button, Card, Checkbox, LinkButton, PageHeader, SelectField, TextArea, TextField } from '@/components/ui';
import { applicationMethods } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Application, Choice } from '@/types';

export default function Edit({ application, campaigns }: { application: Application; campaigns: Choice[] }) {
    const text = (key: keyof Application) => (application[key] as string | null) ?? '';

    return (
        <AppLayout title="Edit application">
            <PageHeader
                title="Edit application"
                description={`${application.opportunity?.title} — ${application.employer?.name}. Change the status from the application page so its history stays complete.`}
            />
            <Form action={`/applications/${application.id}`} method="put">
                {({ errors, processing }) => (
                    <Card>
                        <div className="grid gap-4 sm:grid-cols-2">
                            <TextField
                                label="Date submitted"
                                name="submitted_on"
                                type="date"
                                defaultValue={text('submitted_on')}
                                error={errors.submitted_on}
                            />
                            <SelectField
                                label="How you applied"
                                name="method"
                                options={applicationMethods}
                                defaultValue={application.method}
                                error={errors.method}
                            />
                            <SelectField
                                label="Campaign"
                                name="campaign_id"
                                options={campaigns}
                                placeholder="None"
                                defaultValue={String(application.campaign_id ?? '')}
                                error={errors.campaign_id}
                            />
                            <TextField
                                label="Referral source"
                                name="referral_source"
                                defaultValue={text('referral_source')}
                                error={errors.referral_source}
                            />
                            <TextField
                                label="Resume version submitted"
                                name="resume_version"
                                defaultValue={text('resume_version')}
                                error={errors.resume_version}
                            />
                            <TextField
                                label="Cover letter version submitted"
                                name="cover_letter_version"
                                defaultValue={text('cover_letter_version')}
                                error={errors.cover_letter_version}
                            />
                            <TextField
                                label="Expected response by"
                                name="expected_response_on"
                                type="date"
                                defaultValue={text('expected_response_on')}
                                error={errors.expected_response_on}
                            />
                            <TextField
                                label="Follow up on"
                                name="follow_up_on"
                                type="date"
                                defaultValue={text('follow_up_on')}
                                error={errors.follow_up_on}
                            />
                            <TextField
                                label="Closed on"
                                name="closed_on"
                                type="date"
                                defaultValue={text('closed_on')}
                                error={errors.closed_on}
                            />
                            <TextField
                                label="Closing reason"
                                name="closing_reason"
                                defaultValue={text('closing_reason')}
                                error={errors.closing_reason}
                            />
                            <div className="sm:col-span-2">
                                <TextArea
                                    label="Offer details"
                                    name="offer_details"
                                    defaultValue={text('offer_details')}
                                    error={errors.offer_details}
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
                            <Checkbox
                                label="Remind me to follow up"
                                name="reminders_enabled"
                                defaultChecked={application.reminders_enabled}
                            />
                        </div>
                        <div className="mt-6 flex gap-2">
                            <Button disabled={processing}>Save application</Button>
                            <LinkButton href={`/applications/${application.id}`}>Cancel</LinkButton>
                        </div>
                    </Card>
                )}
            </Form>
        </AppLayout>
    );
}
