import { Form, Link, router } from '@inertiajs/react';

import {
    Button,
    Card,
    Cell,
    DeleteButton,
    DescriptionList,
    LinkButton,
    PageHeader,
    SelectField,
    Table,
    TextArea,
    TextField,
} from '@/components/ui';
import { formatDate } from '@/lib/format';
import { assistanceKinds, label, providerKinds, suitabilities } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Provider, Referral } from '@/types';

interface AssistanceActivity {
    id: number;
    kind: string;
    occurred_on: string;
    description: string | null;
}

export default function Show({
    provider,
    activities,
    referrals,
}: {
    provider: Provider;
    activities: AssistanceActivity[];
    referrals: Referral[];
}) {
    const today = new Date().toISOString().slice(0, 10);

    return (
        <AppLayout title={provider.organization_name}>
            <PageHeader
                title={provider.organization_name}
                description={provider.program_name ?? undefined}
                actions={
                    <>
                        <LinkButton href={`/referrals/create?provider_id=${provider.id}`} variant="primary">
                            Record a referral
                        </LinkButton>
                        <LinkButton href={`/assistance-providers/${provider.id}/edit`}>Edit</LinkButton>
                        <DeleteButton
                            href={`/assistance-providers/${provider.id}`}
                            confirm="Delete this provider and its assistance history? Referrals are kept without a provider."
                        />
                    </>
                }
            />
            <div className="flex flex-col gap-6">
                <Card title="Details">
                    <DescriptionList
                        items={[
                            ['Type', label(providerKinds, provider.kind)],
                            ['Representative', provider.representative_name],
                            ['Email', provider.email],
                            ['Telephone', provider.phone],
                            [
                                'Participation',
                                `${formatDate(provider.started_on)} – ${provider.ended_on ? formatDate(provider.ended_on) : 'ongoing'}`,
                            ],
                            ['Notes', provider.notes],
                        ]}
                    />
                </Card>
                <Card title="Assistance received">
                    {activities.length > 0 && (
                        <ul className="mb-6 divide-y divide-slate-200 dark:divide-slate-800">
                            {activities.map((activity) => (
                                <li key={activity.id} className="flex items-start justify-between gap-3 py-2 text-sm">
                                    <div>
                                        <p className="font-medium">
                                            {label(assistanceKinds, activity.kind)} · {formatDate(activity.occurred_on)}
                                        </p>
                                        {activity.description && (
                                            <p className="whitespace-pre-line">{activity.description}</p>
                                        )}
                                    </div>
                                    <button
                                        type="button"
                                        className="text-sm underline"
                                        onClick={() =>
                                            window.confirm('Remove this entry?') &&
                                            router.delete(`/assistance-activities/${activity.id}`, {
                                                preserveScroll: true,
                                            })
                                        }
                                    >
                                        Remove
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                    <Form
                        action={`/assistance-providers/${provider.id}/activities`}
                        method="post"
                        resetOnSuccess
                        options={{ preserveScroll: true }}
                        className="grid gap-4 sm:grid-cols-2"
                    >
                        {({ errors, processing }) => (
                            <>
                                <SelectField
                                    label="Assistance"
                                    name="kind"
                                    options={assistanceKinds}
                                    defaultValue="meeting"
                                    error={errors.kind}
                                />
                                <TextField
                                    label="Date"
                                    name="occurred_on"
                                    type="date"
                                    defaultValue={today}
                                    required
                                    error={errors.occurred_on}
                                />
                                <div className="sm:col-span-2">
                                    <TextArea
                                        label="Description"
                                        name="description"
                                        rows={2}
                                        error={errors.description}
                                    />
                                </div>
                                <div>
                                    <Button disabled={processing}>Record assistance</Button>
                                </div>
                            </>
                        )}
                    </Form>
                </Card>
                <Card title="Referrals from this provider">
                    {referrals.length === 0 ? (
                        <p className="text-sm text-slate-600 dark:text-slate-400">No referrals recorded.</p>
                    ) : (
                        <Table caption="Referrals" headers={['Date', 'Opportunity', 'Suitability', 'Applied']}>
                            {referrals.map((referral) => (
                                <tr key={referral.id}>
                                    <Cell>{formatDate(referral.referred_on)}</Cell>
                                    <Cell>
                                        <Link href={`/opportunities/${referral.opportunity_id}`} className="underline">
                                            {referral.opportunity?.title} — {referral.opportunity?.employer?.name}
                                        </Link>
                                    </Cell>
                                    <Cell>{label(suitabilities, referral.suitability)}</Cell>
                                    <Cell>
                                        {referral.opportunity?.applications?.some((a) => a.submitted_on) ? 'Yes' : 'No'}
                                    </Cell>
                                </tr>
                            ))}
                        </Table>
                    )}
                </Card>
            </div>
        </AppLayout>
    );
}
