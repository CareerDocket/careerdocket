import { Form, Link } from '@inertiajs/react';

import { ResponsivenessSummary, SummaryCharts } from '@/components/Metrics';
import { Button, Card, EmptyState, LinkButton, SelectField, Stat, TextField } from '@/components/ui';
import { formatDate, formatDateTime, useClock, useTimezone } from '@/lib/format';
import {
    applicationStatuses,
    discoveryChannels,
    employmentTypes,
    interviewKinds,
    label,
    workplaceArrangements,
} from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Choice, Interview, Reminder, Summary } from '@/types';

interface Props {
    summary: Summary;
    snapshot: {
        total_submitted: number;
        active: number;
        this_week: number;
        this_month: number;
        upcoming_interviews: number;
        completed_interviews: number;
        open_reminders: number;
    };
    interviews: Interview[];
    reminders: Reminder[];
    filters: Record<string, string | number | null>;
    hasRecords: boolean;
    range: { from: string; to: string };
    campaigns: Choice[];
    employers: Choice[];
    providers: Choice[];
}

export default function Dashboard(props: Props) {
    const { summary, snapshot, filters } = props;
    const timezone = useTimezone();
    const clock = useClock();
    const value = (key: string) => (filters[key] === null || filters[key] === undefined ? '' : String(filters[key]));

    if (!props.hasRecords) {
        return (
            <AppLayout title="Dashboard">
                <h1 className="mb-6 text-2xl font-semibold tracking-tight">Dashboard</h1>
                <EmptyState
                    title="Welcome to CareerDocket"
                    action={
                        <div className="flex flex-wrap justify-center gap-2">
                            <LinkButton href="/employers/create" variant="primary">
                                Add an employer
                            </LinkButton>
                            <LinkButton href="/campaigns/create">Start a campaign</LinkButton>
                        </div>
                    }
                >
                    Start by adding an employer and saving an opportunity. When you apply, record the application and
                    every response you receive. Your dashboard fills in from your real records only.
                </EmptyState>
            </AppLayout>
        );
    }

    return (
        <AppLayout title="Dashboard">
            <div className="mb-6 flex flex-wrap items-center justify-between gap-3">
                <h1 className="text-2xl font-semibold tracking-tight">Dashboard</h1>
                <div className="flex gap-2">
                    <LinkButton href="/applications/create" variant="primary">
                        Record an application
                    </LinkButton>
                    <LinkButton href="/opportunities/create">Save an opportunity</LinkButton>
                </div>
            </div>

            <div className="mb-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <Stat
                    label="Total applications"
                    value={snapshot.total_submitted}
                    detail={`${snapshot.active} active`}
                />
                <Stat label="This week" value={snapshot.this_week} detail={`${snapshot.this_month} this month`} />
                <Stat
                    label="Upcoming interviews"
                    value={snapshot.upcoming_interviews}
                    detail={`${snapshot.completed_interviews} completed`}
                />
                <Stat label="Open reminders" value={snapshot.open_reminders} />
            </div>

            <div className="mb-6 grid gap-6 lg:grid-cols-2">
                <Card
                    title="Upcoming interviews"
                    actions={
                        <Link href="/interviews" className="text-sm underline">
                            All interviews
                        </Link>
                    }
                >
                    {props.interviews.length === 0 ? (
                        <p className="text-sm text-slate-600 dark:text-slate-400">No interviews scheduled.</p>
                    ) : (
                        <ul className="flex flex-col gap-3 text-sm">
                            {props.interviews.map((interview) => (
                                <li key={interview.id}>
                                    <Link
                                        href={`/applications/${interview.job_application_id}`}
                                        className="font-medium underline-offset-2 hover:underline"
                                    >
                                        {interview.application?.opportunity?.title} —{' '}
                                        {interview.application?.employer?.name}
                                    </Link>
                                    <p className="text-slate-600 dark:text-slate-400">
                                        {formatDateTime(interview.scheduled_at, interview.timezone)} ·{' '}
                                        {label(interviewKinds, interview.kind)}
                                    </p>
                                </li>
                            ))}
                        </ul>
                    )}
                </Card>
                <Card
                    title="Reminders due this week"
                    actions={
                        <Link href="/reminders" className="text-sm underline">
                            All reminders
                        </Link>
                    }
                >
                    {props.reminders.length === 0 ? (
                        <p className="text-sm text-slate-600 dark:text-slate-400">
                            Nothing due in the next seven days.
                        </p>
                    ) : (
                        <ul className="flex flex-col gap-3 text-sm">
                            {props.reminders.map((reminder) => (
                                <li key={reminder.id}>
                                    <p className="font-medium">{reminder.title}</p>
                                    <p className="text-slate-600 dark:text-slate-400">
                                        {reminder.due_at < clock.now ? 'Overdue since ' : 'Due '}
                                        {formatDateTime(reminder.due_at, timezone)}
                                        {reminder.application &&
                                            ` · ${reminder.application.opportunity?.title}, ${reminder.application.employer?.name}`}
                                    </p>
                                </li>
                            ))}
                        </ul>
                    )}
                </Card>
            </div>

            <Card title="Filters">
                <Form action="/dashboard" method="get" className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <TextField label="From" name="from" type="date" defaultValue={props.range.from} />
                    <TextField label="To" name="to" type="date" defaultValue={props.range.to} />
                    <SelectField
                        label="Campaign"
                        name="campaign_id"
                        options={props.campaigns}
                        placeholder="All campaigns"
                        defaultValue={value('campaign_id')}
                    />
                    <SelectField
                        label="Employer"
                        name="employer_id"
                        options={props.employers}
                        placeholder="All employers"
                        defaultValue={value('employer_id')}
                    />
                    <SelectField
                        label="Job source"
                        name="channel"
                        options={discoveryChannels}
                        placeholder="All sources"
                        defaultValue={value('channel')}
                    />
                    <SelectField
                        label="Assistance provider"
                        name="provider_id"
                        options={props.providers}
                        placeholder="Any"
                        defaultValue={value('provider_id')}
                    />
                    <SelectField
                        label="Employment type"
                        name="employment_type"
                        options={employmentTypes}
                        placeholder="All types"
                        defaultValue={value('employment_type')}
                    />
                    <SelectField
                        label="Workplace"
                        name="workplace_arrangement"
                        options={workplaceArrangements}
                        placeholder="All arrangements"
                        defaultValue={value('workplace_arrangement')}
                    />
                    <SelectField
                        label="Current status"
                        name="status"
                        options={applicationStatuses}
                        placeholder="All statuses"
                        defaultValue={value('status')}
                    />
                    <div className="flex items-end gap-2">
                        <Button>Apply filters</Button>
                        <Link href="/dashboard" className="px-2 py-2 text-sm underline">
                            Reset
                        </Link>
                    </div>
                </Form>
            </Card>

            <div className="mt-6 flex flex-col gap-6">
                <div>
                    <h2 className="mb-1 text-lg font-semibold">
                        {formatDate(props.range.from)} – {formatDate(props.range.to)}
                    </h2>
                    <p className="mb-4 text-sm text-slate-600 dark:text-slate-400">
                        Rates count distinct submitted applications. Silence is never counted as rejection. See the
                        metric definitions in any report.
                    </p>
                    <ResponsivenessSummary summary={summary} />
                </div>
                <SummaryCharts summary={summary} />
            </div>
        </AppLayout>
    );
}
