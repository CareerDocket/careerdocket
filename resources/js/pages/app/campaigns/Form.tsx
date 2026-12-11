import { Form } from '@inertiajs/react';

import { Button, Card, LinkButton, PageHeader, SelectField, TextArea, TextField } from '@/components/ui';
import { campaignStatuses } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Campaign } from '@/types';

export default function CampaignForm({ campaign, today }: { campaign: Campaign | null; today: string }) {
    const title = campaign ? `Edit ${campaign.name}` : 'New campaign';

    return (
        <AppLayout title={title}>
            <PageHeader title={title} />
            <Form action={campaign ? `/campaigns/${campaign.id}` : '/campaigns'} method={campaign ? 'put' : 'post'}>
                {({ errors, processing }) => (
                    <Card>
                        <div className="grid gap-4 sm:grid-cols-2">
                            <div className="sm:col-span-2">
                                <TextField
                                    label="Name"
                                    name="name"
                                    required
                                    defaultValue={campaign?.name}
                                    error={errors.name}
                                    placeholder="January–March 2027 search"
                                />
                            </div>
                            <TextField
                                label="Start date"
                                name="starts_on"
                                type="date"
                                required
                                defaultValue={campaign?.starts_on ?? today}
                                error={errors.starts_on}
                            />
                            <TextField
                                label="End date"
                                name="ends_on"
                                type="date"
                                defaultValue={campaign?.ends_on ?? ''}
                                hint="Optional."
                                error={errors.ends_on}
                            />
                            <SelectField
                                label="Status"
                                name="status"
                                options={campaignStatuses}
                                defaultValue={campaign?.status ?? 'active'}
                                error={errors.status}
                            />
                            <div />
                            <TextField
                                label="Target number of applications"
                                name="target_application_count"
                                type="number"
                                min={0}
                                defaultValue={campaign?.target_application_count ?? ''}
                                error={errors.target_application_count}
                            />
                            <TextField
                                label="Target number of interviews"
                                name="target_interview_count"
                                type="number"
                                min={0}
                                defaultValue={campaign?.target_interview_count ?? ''}
                                error={errors.target_interview_count}
                            />
                            <div className="sm:col-span-2">
                                <TextArea
                                    label="Description"
                                    name="description"
                                    defaultValue={campaign?.description ?? ''}
                                    error={errors.description}
                                />
                            </div>
                            <div className="sm:col-span-2">
                                <TextArea
                                    label="Employment goals"
                                    name="goals"
                                    defaultValue={campaign?.goals ?? ''}
                                    error={errors.goals}
                                />
                            </div>
                            <div className="sm:col-span-2">
                                <TextArea
                                    label="Notes"
                                    name="notes"
                                    defaultValue={campaign?.notes ?? ''}
                                    error={errors.notes}
                                />
                            </div>
                        </div>
                        <div className="mt-6 flex gap-2">
                            <Button disabled={processing}>Save campaign</Button>
                            <LinkButton href={campaign ? `/campaigns/${campaign.id}` : '/campaigns'}>Cancel</LinkButton>
                        </div>
                    </Card>
                )}
            </Form>
        </AppLayout>
    );
}
