import { Form } from '@inertiajs/react';

import { Button, Card, DeleteButton, LinkButton, PageHeader, SelectField, TextArea, TextField } from '@/components/ui';
import { toLocalInput } from '@/lib/format';
import { interviewKinds, interviewStatuses, thankYouStatuses } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Choice, Interview } from '@/types';

interface Props {
    interview: Interview | null;
    applicationId: number | null;
    timezone: string;
    applications: Choice[];
}

export default function InterviewForm({ interview, applicationId, timezone, applications }: Props) {
    const title = interview ? 'Edit interview' : 'Schedule an interview';
    const text = (key: keyof Interview) => (interview?.[key] as string | null | undefined) ?? '';

    return (
        <AppLayout title={title}>
            <PageHeader
                title={title}
                actions={
                    interview && <DeleteButton href={`/interviews/${interview.id}`} confirm="Remove this interview?" />
                }
            />
            <Form
                action={interview ? `/interviews/${interview.id}` : '/interviews'}
                method={interview ? 'put' : 'post'}
                className="flex flex-col gap-6"
            >
                {({ errors, processing }) => (
                    <>
                        <Card title="When and where">
                            <div className="grid gap-4 sm:grid-cols-2">
                                <div className="sm:col-span-2">
                                    <SelectField
                                        label="Application"
                                        name="job_application_id"
                                        required
                                        options={applications}
                                        placeholder="Choose an application"
                                        defaultValue={String(interview?.job_application_id ?? applicationId ?? '')}
                                        error={errors.job_application_id}
                                    />
                                </div>
                                <TextField
                                    label="Date and time"
                                    name="scheduled_at"
                                    type="datetime-local"
                                    required
                                    defaultValue={
                                        interview ? toLocalInput(interview.scheduled_at, interview.timezone) : ''
                                    }
                                    error={errors.scheduled_at}
                                />
                                <TextField
                                    label="Timezone"
                                    name="timezone"
                                    required
                                    defaultValue={interview?.timezone ?? timezone}
                                    hint="An IANA name, such as America/Chicago."
                                    error={errors.timezone}
                                />
                                <TextField
                                    label="Duration (minutes)"
                                    name="duration_minutes"
                                    type="number"
                                    min={5}
                                    defaultValue={interview?.duration_minutes ?? ''}
                                    error={errors.duration_minutes}
                                />
                                <SelectField
                                    label="Type"
                                    name="kind"
                                    options={interviewKinds}
                                    defaultValue={interview?.kind ?? 'video'}
                                    error={errors.kind}
                                />
                                <TextField
                                    label="Stage"
                                    name="stage"
                                    placeholder="Phone screen, second round…"
                                    defaultValue={text('stage')}
                                    error={errors.stage}
                                />
                                <SelectField
                                    label="Status"
                                    name="status"
                                    options={interviewStatuses}
                                    defaultValue={interview?.status ?? 'scheduled'}
                                    error={errors.status}
                                />
                                <TextField
                                    label="Location"
                                    name="location"
                                    defaultValue={text('location')}
                                    error={errors.location}
                                />
                                <TextField
                                    label="Meeting URL"
                                    name="meeting_url"
                                    type="url"
                                    defaultValue={text('meeting_url')}
                                    error={errors.meeting_url}
                                />
                                <div className="sm:col-span-2">
                                    <TextArea
                                        label="Interviewers"
                                        name="interviewers"
                                        rows={2}
                                        defaultValue={text('interviewers')}
                                        error={errors.interviewers}
                                    />
                                </div>
                            </div>
                        </Card>
                        <Card title="Preparation and follow-up">
                            <div className="grid gap-4 sm:grid-cols-2">
                                <div className="sm:col-span-2">
                                    <TextArea
                                        label="Preparation notes"
                                        name="preparation_notes"
                                        defaultValue={text('preparation_notes')}
                                        error={errors.preparation_notes}
                                    />
                                </div>
                                <div className="sm:col-span-2">
                                    <TextArea
                                        label="Questions asked"
                                        name="questions_asked"
                                        defaultValue={text('questions_asked')}
                                        error={errors.questions_asked}
                                    />
                                </div>
                                <div className="sm:col-span-2">
                                    <TextArea
                                        label="Follow-up notes"
                                        name="follow_up_notes"
                                        defaultValue={text('follow_up_notes')}
                                        error={errors.follow_up_notes}
                                    />
                                </div>
                                <TextField
                                    label="Outcome"
                                    name="outcome"
                                    defaultValue={text('outcome')}
                                    error={errors.outcome}
                                />
                                <TextField
                                    label="Expected employer response by"
                                    name="expected_response_on"
                                    type="date"
                                    defaultValue={text('expected_response_on')}
                                    error={errors.expected_response_on}
                                />
                                <SelectField
                                    label="Thank-you message"
                                    name="thank_you_status"
                                    options={thankYouStatuses}
                                    defaultValue={interview?.thank_you_status ?? 'not_sent'}
                                    error={errors.thank_you_status}
                                />
                            </div>
                        </Card>
                        <div className="flex gap-2">
                            <Button disabled={processing}>Save interview</Button>
                            <LinkButton href="/interviews">Cancel</LinkButton>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
