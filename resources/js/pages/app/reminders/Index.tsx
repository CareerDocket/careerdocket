import { Form, Link, router } from '@inertiajs/react';

import {
    Button,
    Card,
    EmptyState,
    LinkButton,
    PageHeader,
    Pagination,
    SelectField,
    TextArea,
    TextField,
} from '@/components/ui';
import { formatDateTime, toLocalInput, useClock } from '@/lib/format';
import { label, reminderKinds } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Choice, Paginator, Reminder } from '@/types';

interface Props {
    reminders: Paginator<Reminder>;
    filters: { completed: boolean };
    timezone: string;
    applications: Choice[];
}

export default function Index({ reminders, filters, timezone, applications }: Props) {
    const clock = useClock();

    return (
        <AppLayout title="Reminders">
            <PageHeader
                title="Reminders"
                description="CareerDocket suggests follow-ups and interview reminders automatically. It never contacts employers for you."
                actions={
                    <LinkButton href={filters.completed ? '/reminders' : '/reminders?completed=1'}>
                        {filters.completed ? 'Show open reminders' : 'Show completed'}
                    </LinkButton>
                }
            />
            <div className="grid gap-6 lg:grid-cols-[1fr_22rem]">
                <div>
                    {reminders.data.length === 0 ? (
                        <EmptyState title={filters.completed ? 'No completed reminders' : 'No open reminders'} />
                    ) : (
                        <ul className="flex flex-col gap-3">
                            {reminders.data.map((reminder) => {
                                const overdue = !reminder.completed_at && reminder.due_at < clock.now;
                                return (
                                    <li
                                        key={reminder.id}
                                        className="rounded-lg border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-slate-900"
                                    >
                                        <div className="flex flex-wrap items-start justify-between gap-3">
                                            <div>
                                                <p className="font-medium">{reminder.title}</p>
                                                <p className="text-sm text-slate-600 dark:text-slate-400">
                                                    {label(reminderKinds, reminder.kind)} ·{' '}
                                                    {overdue && (
                                                        <strong className="text-amber-800 dark:text-amber-300">
                                                            Overdue ·{' '}
                                                        </strong>
                                                    )}
                                                    Due {formatDateTime(reminder.due_at, timezone)}
                                                </p>
                                                {reminder.application && (
                                                    <Link
                                                        href={`/applications/${reminder.application.id}`}
                                                        className="text-sm underline"
                                                    >
                                                        {reminder.application.opportunity?.title} —{' '}
                                                        {reminder.application.employer?.name}
                                                    </Link>
                                                )}
                                                {reminder.notes && (
                                                    <p className="mt-1 text-sm whitespace-pre-line">{reminder.notes}</p>
                                                )}
                                            </div>
                                            <div className="flex gap-2">
                                                {reminder.completed_at ? (
                                                    <Button
                                                        type="button"
                                                        variant="secondary"
                                                        onClick={() =>
                                                            router.delete(`/reminders/${reminder.id}/completion`, {
                                                                preserveScroll: true,
                                                            })
                                                        }
                                                    >
                                                        Reopen
                                                    </Button>
                                                ) : (
                                                    <Button
                                                        type="button"
                                                        onClick={() =>
                                                            router.post(
                                                                `/reminders/${reminder.id}/completion`,
                                                                {},
                                                                { preserveScroll: true },
                                                            )
                                                        }
                                                    >
                                                        Mark complete
                                                    </Button>
                                                )}
                                                <Button
                                                    type="button"
                                                    variant="secondary"
                                                    onClick={() =>
                                                        window.confirm('Delete this reminder?') &&
                                                        router.delete(`/reminders/${reminder.id}`, {
                                                            preserveScroll: true,
                                                        })
                                                    }
                                                >
                                                    Delete
                                                </Button>
                                            </div>
                                        </div>
                                    </li>
                                );
                            })}
                        </ul>
                    )}
                    <Pagination links={reminders.links} />
                </div>
                <Card title="Add a reminder">
                    <Form
                        action="/reminders"
                        method="post"
                        resetOnSuccess
                        options={{ preserveScroll: true }}
                        className="flex flex-col gap-4"
                    >
                        {({ errors, processing }) => (
                            <>
                                <TextField label="Title" name="title" required error={errors.title} />
                                <SelectField
                                    label="Type"
                                    name="kind"
                                    options={reminderKinds}
                                    defaultValue="custom"
                                    error={errors.kind}
                                />
                                <TextField
                                    label="Due"
                                    name="due_at"
                                    type="datetime-local"
                                    required
                                    defaultValue={toLocalInput(clock.now, timezone)}
                                    error={errors.due_at}
                                />
                                <SelectField
                                    label="Application"
                                    name="job_application_id"
                                    options={applications}
                                    placeholder="None"
                                    error={errors.job_application_id}
                                />
                                <TextArea label="Notes" name="notes" rows={2} error={errors.notes} />
                                <div>
                                    <Button disabled={processing}>Add reminder</Button>
                                </div>
                            </>
                        )}
                    </Form>
                </Card>
            </div>
        </AppLayout>
    );
}
