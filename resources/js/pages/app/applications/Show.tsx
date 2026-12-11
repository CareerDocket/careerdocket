import { Form, Link, router } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { useState } from 'react';

import { StatusBadge } from '@/components/StatusBadge';
import {
    Badge,
    Button,
    Card,
    DeleteButton,
    DescriptionList,
    LinkButton,
    PageHeader,
    SelectField,
    TextArea,
    TextField,
} from '@/components/ui';
import { days, formatDate, formatDateTime, toLocalInput, useClock, useTimezone } from '@/lib/format';
import {
    activityKinds,
    applicationMethods,
    applicationStatuses,
    interviewKinds,
    interviewStatuses,
    label,
    responseTypes,
} from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Activity, Application, Barrier, Contact, Interview, Reminder, StatusChange } from '@/types';

interface Responsiveness {
    days_since_submission: number | null;
    days_to_first_acknowledgment: number | null;
    days_to_first_human_response: number | null;
    days_since_last_employer_communication: number | null;
    days_since_last_follow_up: number | null;
    threshold_days: number;
    classification: string;
    statement: string;
}

interface Props {
    application: Application;
    history: StatusChange[];
    activities: Activity[];
    interviews: Interview[];
    barriers: Barrier[];
    reminders: Reminder[];
    contacts: Contact[];
    responsiveness: Responsiveness;
}

type Entry = { at: string; key: string; node: ReactNode };

export default function Show(props: Props) {
    const { application, responsiveness } = props;
    const timezone = useTimezone();
    const clock = useClock();
    const [editing, setEditing] = useState<string | null>(null);

    const entries: Entry[] = [
        ...props.history.map((change) => ({
            at: change.effective_at,
            key: `s${change.id}`,
            node: (
                <>
                    <p className="font-medium">
                        Status: {change.from_status ? `${label(applicationStatuses, change.from_status)} → ` : ''}
                        {label(applicationStatuses, change.to_status)}
                    </p>
                    {change.explanation && <p className="whitespace-pre-line">{change.explanation}</p>}
                </>
            ),
        })),
        ...props.activities.map((activity) => ({
            at: activity.occurred_at,
            key: `a${activity.id}`,
            node:
                editing === activity.id ? (
                    <ActivityForm
                        application={application}
                        contacts={props.contacts}
                        activity={activity}
                        onDone={() => setEditing(null)}
                    />
                ) : (
                    <>
                        <p className="flex flex-wrap items-center gap-2 font-medium">
                            {label(activityKinds, activity.kind)}
                            {activity.response_type !== 'not_a_response' && (
                                <Badge tone={activity.response_type === 'human' ? 'good' : 'neutral'}>
                                    {label(responseTypes, activity.response_type)}
                                </Badge>
                            )}
                        </p>
                        {activity.employer_contact && (
                            <p className="text-slate-600 dark:text-slate-400">With {activity.employer_contact.name}</p>
                        )}
                        {activity.description && <p className="whitespace-pre-line">{activity.description}</p>}
                        {activity.follow_up_action && (
                            <p className="text-slate-600 dark:text-slate-400">
                                Follow-up: {activity.follow_up_action}{' '}
                                {activity.follow_up_on && `by ${formatDate(activity.follow_up_on)}`}
                            </p>
                        )}
                        <p className="mt-1 flex flex-wrap gap-3 text-xs text-slate-500">
                            <span>Recorded {formatDateTime(activity.created_at, timezone)}</span>
                            {activity.updated_at !== activity.created_at && (
                                <span>Edited {formatDateTime(activity.updated_at, timezone)}</span>
                            )}
                            <button type="button" className="underline" onClick={() => setEditing(activity.id)}>
                                Edit
                            </button>
                            <button
                                type="button"
                                className="underline"
                                onClick={() =>
                                    window.confirm('Remove this activity?') &&
                                    router.delete(`/activities/${activity.id}`, { preserveScroll: true })
                                }
                            >
                                Remove
                            </button>
                        </p>
                    </>
                ),
        })),
    ].sort((a, b) => b.at.localeCompare(a.at));

    return (
        <AppLayout title={application.opportunity?.title ?? 'Application'}>
            <PageHeader
                title={application.opportunity?.title ?? 'Application'}
                description={application.employer?.name}
                actions={
                    <>
                        <LinkButton href={`/interviews/create?application_id=${application.id}`}>
                            Schedule interview
                        </LinkButton>
                        <LinkButton href={`/barriers/create?application_id=${application.id}`}>
                            Record barrier
                        </LinkButton>
                        <LinkButton href={`/applications/${application.id}/edit`}>Edit</LinkButton>
                        <DeleteButton
                            href={`/applications/${application.id}`}
                            confirm="Delete this application and its history, activities and interviews?"
                        />
                    </>
                }
            />
            <div className="grid gap-6 lg:grid-cols-[1fr_22rem]">
                <div className="flex flex-col gap-6">
                    <Card title="Employer responsiveness">
                        <p className="mb-4 text-sm font-medium">{responsiveness.statement}</p>
                        <DescriptionList
                            items={[
                                ['Days since submission', days(responsiveness.days_since_submission)],
                                ['Time to first acknowledgment', days(responsiveness.days_to_first_acknowledgment)],
                                ['Time to first human response', days(responsiveness.days_to_first_human_response)],
                                [
                                    'Since last employer communication',
                                    days(responsiveness.days_since_last_employer_communication),
                                ],
                                ['Since your last follow-up', days(responsiveness.days_since_last_follow_up)],
                                ['Response threshold', days(responsiveness.threshold_days)],
                            ]}
                        />
                    </Card>

                    <Card title="Record employer communication or activity">
                        <ActivityForm application={application} contacts={props.contacts} />
                    </Card>

                    <Card title="Timeline">
                        {entries.length === 0 ? (
                            <p className="text-sm text-slate-600 dark:text-slate-400">Nothing recorded yet.</p>
                        ) : (
                            <ol className="flex flex-col gap-4 border-l border-slate-200 pl-4 dark:border-slate-700">
                                {entries.map((entry) => (
                                    <li key={entry.key} className="text-sm">
                                        <time
                                            dateTime={entry.at}
                                            className="text-xs text-slate-600 dark:text-slate-400"
                                        >
                                            {formatDateTime(entry.at, timezone)}
                                        </time>
                                        <div className="mt-0.5">{entry.node}</div>
                                    </li>
                                ))}
                            </ol>
                        )}
                    </Card>
                </div>

                <div className="flex flex-col gap-6">
                    <Card title="Status">
                        <div className="mb-4">
                            <StatusBadge status={application.status} />
                        </div>
                        <Form
                            action={`/applications/${application.id}/status`}
                            method="post"
                            options={{ preserveScroll: true }}
                            resetOnSuccess
                            className="flex flex-col gap-3"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <SelectField
                                        label="New status"
                                        name="status"
                                        options={applicationStatuses}
                                        defaultValue={application.status}
                                        error={errors.status}
                                    />
                                    <TextField
                                        label="Effective"
                                        name="effective_at"
                                        type="datetime-local"
                                        hint="Change this to record a past status change."
                                        defaultValue={toLocalInput(clock.now, timezone)}
                                        error={errors.effective_at}
                                    />
                                    <TextArea
                                        label="Explanation"
                                        name="explanation"
                                        rows={2}
                                        error={errors.explanation}
                                    />
                                    <div>
                                        <Button disabled={processing}>Update status</Button>
                                    </div>
                                </>
                            )}
                        </Form>
                    </Card>

                    <Card title="Details">
                        <DescriptionList
                            items={[
                                ['Submitted', formatDate(application.submitted_on)],
                                ['Method', label(applicationMethods, application.method)],
                                ['Campaign', application.campaign?.name],
                                ['Referral source', application.referral_source],
                                ['Resume version', application.resume_version],
                                ['Cover letter version', application.cover_letter_version],
                                ['Expected response', formatDate(application.expected_response_on)],
                                ['Follow up on', formatDate(application.follow_up_on)],
                                ['Closed on', formatDate(application.closed_on)],
                                ['Closing reason', application.closing_reason],
                                ['Offer details', application.offer_details],
                                ['Notes', application.notes],
                            ]}
                        />
                        <p className="mt-4 text-sm">
                            <Link href={`/opportunities/${application.opportunity_id}`} className="underline">
                                View the opportunity
                            </Link>
                        </p>
                    </Card>

                    <Card title="Interviews">
                        {props.interviews.length === 0 ? (
                            <p className="text-sm text-slate-600 dark:text-slate-400">No interviews recorded.</p>
                        ) : (
                            <ul className="flex flex-col gap-3 text-sm">
                                {props.interviews.map((interview) => (
                                    <li key={interview.id}>
                                        <p className="font-medium">
                                            {label(interviewKinds, interview.kind)}
                                            {interview.stage && ` · ${interview.stage}`}
                                        </p>
                                        <p className="text-slate-600 dark:text-slate-400">
                                            {formatDateTime(interview.scheduled_at, interview.timezone)} ·{' '}
                                            {label(interviewStatuses, interview.status)}
                                        </p>
                                        <p className="flex gap-3">
                                            <Link href={`/interviews/${interview.id}/edit`} className="underline">
                                                Edit
                                            </Link>
                                            <a href={`/interviews/${interview.id}/calendar`} className="underline">
                                                Add to calendar (.ics)
                                            </a>
                                        </p>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </Card>

                    <Card title="Open reminders">
                        {props.reminders.length === 0 ? (
                            <p className="text-sm text-slate-600 dark:text-slate-400">None.</p>
                        ) : (
                            <ul className="flex flex-col gap-2 text-sm">
                                {props.reminders.map((reminder) => (
                                    <li key={reminder.id}>
                                        {reminder.title} — {formatDateTime(reminder.due_at, timezone)}
                                    </li>
                                ))}
                            </ul>
                        )}
                    </Card>

                    <Card title="Barriers">
                        {props.barriers.length === 0 ? (
                            <p className="text-sm text-slate-600 dark:text-slate-400">None recorded.</p>
                        ) : (
                            <ul className="flex flex-col gap-2 text-sm">
                                {props.barriers.map((barrier) => (
                                    <li key={barrier.id}>
                                        <span className="font-medium">{barrier.barrier_category?.name}:</span>{' '}
                                        {barrier.description}
                                    </li>
                                ))}
                            </ul>
                        )}
                    </Card>
                </div>
            </div>
        </AppLayout>
    );
}

function ActivityForm({
    application,
    contacts,
    activity,
    onDone,
}: {
    application: Application;
    contacts: Contact[];
    activity?: Activity;
    onDone?: () => void;
}) {
    const timezone = useTimezone();
    const clock = useClock();

    return (
        <Form
            action={activity ? `/activities/${activity.id}` : `/applications/${application.id}/activities`}
            method={activity ? 'put' : 'post'}
            options={{ preserveScroll: true }}
            resetOnSuccess={!activity}
            onSuccess={onDone}
            className="grid gap-4 sm:grid-cols-2"
        >
            {({ errors, processing }) => (
                <>
                    <SelectField
                        label="What happened"
                        name="kind"
                        options={activityKinds}
                        defaultValue={activity?.kind ?? 'human_response'}
                        error={errors.kind}
                    />
                    <SelectField
                        label="Communication type"
                        name="response_type"
                        hint="Leave on automatic to use the usual type for this activity. Uncertain messages can stay unclassified."
                        options={responseTypes}
                        placeholder="Automatic"
                        defaultValue={activity?.response_type ?? ''}
                        error={errors.response_type}
                    />
                    <TextField
                        label="When"
                        name="occurred_at"
                        type="datetime-local"
                        required
                        defaultValue={toLocalInput(activity?.occurred_at ?? clock.now, timezone)}
                        error={errors.occurred_at}
                    />
                    <SelectField
                        label="Employer contact"
                        name="employer_contact_id"
                        options={contacts.map((contact) => ({ id: contact.id, label: contact.name }))}
                        placeholder="None"
                        defaultValue={String(activity?.employer_contact_id ?? '')}
                        error={errors.employer_contact_id}
                    />
                    <div className="sm:col-span-2">
                        <TextArea
                            label="Description"
                            name="description"
                            rows={3}
                            defaultValue={activity?.description ?? ''}
                            error={errors.description}
                        />
                    </div>
                    <TextField
                        label="Follow-up action"
                        name="follow_up_action"
                        defaultValue={activity?.follow_up_action ?? ''}
                        error={errors.follow_up_action}
                    />
                    <TextField
                        label="Follow up by"
                        name="follow_up_on"
                        type="date"
                        defaultValue={activity?.follow_up_on ?? ''}
                        error={errors.follow_up_on}
                    />
                    <div className="flex gap-2">
                        <Button disabled={processing}>{activity ? 'Save changes' : 'Record activity'}</Button>
                        {activity && (
                            <Button type="button" variant="secondary" onClick={onDone}>
                                Cancel
                            </Button>
                        )}
                    </div>
                </>
            )}
        </Form>
    );
}
