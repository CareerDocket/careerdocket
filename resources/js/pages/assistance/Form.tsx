import { Form } from '@inertiajs/react';

import { Button, Card, LinkButton, PageHeader, SelectField, TextArea, TextField } from '@/components/ui';
import { providerKinds } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Provider } from '@/types';

export default function ProviderForm({ provider }: { provider: Provider | null }) {
    const title = provider ? `Edit ${provider.organization_name}` : 'Add an assistance provider';
    const text = (key: keyof Provider) => (provider?.[key] as string | null | undefined) ?? '';

    return (
        <AppLayout title={title}>
            <PageHeader title={title} />
            <Form
                action={provider ? `/assistance-providers/${provider.id}` : '/assistance-providers'}
                method={provider ? 'put' : 'post'}
            >
                {({ errors, processing }) => (
                    <Card>
                        <div className="grid gap-4 sm:grid-cols-2">
                            <TextField
                                label="Organization"
                                name="organization_name"
                                required
                                defaultValue={text('organization_name')}
                                error={errors.organization_name}
                            />
                            <TextField
                                label="Program"
                                name="program_name"
                                defaultValue={text('program_name')}
                                error={errors.program_name}
                            />
                            <SelectField
                                label="Type"
                                name="kind"
                                options={providerKinds}
                                defaultValue={provider?.kind ?? 'other'}
                                error={errors.kind}
                            />
                            <TextField
                                label="Counselor or representative"
                                name="representative_name"
                                defaultValue={text('representative_name')}
                                error={errors.representative_name}
                            />
                            <TextField
                                label="Email"
                                name="email"
                                type="email"
                                defaultValue={text('email')}
                                error={errors.email}
                            />
                            <TextField
                                label="Telephone"
                                name="phone"
                                type="tel"
                                defaultValue={text('phone')}
                                error={errors.phone}
                            />
                            <TextField
                                label="Participation started"
                                name="started_on"
                                type="date"
                                defaultValue={text('started_on')}
                                error={errors.started_on}
                            />
                            <TextField
                                label="Participation ended"
                                name="ended_on"
                                type="date"
                                defaultValue={text('ended_on')}
                                error={errors.ended_on}
                            />
                            <div className="sm:col-span-2">
                                <TextArea
                                    label="Notes"
                                    name="notes"
                                    defaultValue={text('notes')}
                                    error={errors.notes}
                                />
                            </div>
                        </div>
                        <div className="mt-6 flex gap-2">
                            <Button disabled={processing}>Save provider</Button>
                            <LinkButton href="/assistance-providers">Cancel</LinkButton>
                        </div>
                    </Card>
                )}
            </Form>
        </AppLayout>
    );
}
