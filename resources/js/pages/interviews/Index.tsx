import { Link } from '@inertiajs/react';

import { Cell, EmptyState, LinkButton, PageHeader, Pagination, Table } from '@/components/ui';
import { formatDateTime } from '@/lib/format';
import { interviewKinds, interviewStatuses, label, thankYouStatuses } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Interview, Paginator } from '@/types';

export default function Index({
    interviews,
    filters,
}: {
    interviews: Paginator<Interview>;
    filters: { past: boolean };
}) {
    return (
        <AppLayout title="Interviews">
            <PageHeader
                title="Interviews"
                actions={
                    <>
                        <LinkButton href={filters.past ? '/interviews' : '/interviews?past=1'}>
                            {filters.past ? 'Show upcoming' : 'Show past interviews'}
                        </LinkButton>
                        <LinkButton href="/interviews/create" variant="primary">
                            Schedule an interview
                        </LinkButton>
                    </>
                }
            />
            <h2 className="mb-3 text-lg font-semibold">{filters.past ? 'Past interviews' : 'Upcoming interviews'}</h2>
            {interviews.data.length === 0 ? (
                <EmptyState title={filters.past ? 'No past interviews' : 'No upcoming interviews'} />
            ) : (
                <>
                    <Table
                        caption="Interviews"
                        headers={['When', 'Position', 'Type', 'Stage', 'Status', 'Thank-you', '']}
                    >
                        {interviews.data.map((interview) => (
                            <tr key={interview.id}>
                                <Cell>{formatDateTime(interview.scheduled_at, interview.timezone)}</Cell>
                                <Cell>
                                    <Link
                                        href={`/applications/${interview.job_application_id}`}
                                        className="underline-offset-2 hover:underline"
                                    >
                                        {interview.application?.opportunity?.title} —{' '}
                                        {interview.application?.employer?.name}
                                    </Link>
                                </Cell>
                                <Cell>{label(interviewKinds, interview.kind)}</Cell>
                                <Cell>{interview.stage ?? '—'}</Cell>
                                <Cell>{label(interviewStatuses, interview.status)}</Cell>
                                <Cell>{label(thankYouStatuses, interview.thank_you_status)}</Cell>
                                <Cell>
                                    <Link href={`/interviews/${interview.id}/edit`} className="underline">
                                        Edit
                                    </Link>
                                </Cell>
                            </tr>
                        ))}
                    </Table>
                    <Pagination links={interviews.links} />
                </>
            )}
        </AppLayout>
    );
}
