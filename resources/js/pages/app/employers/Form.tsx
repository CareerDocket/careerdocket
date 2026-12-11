import { Form } from '@inertiajs/react';

import { Button, Card, LinkButton, PageHeader, TextArea, TextField } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Employer } from '@/types';

export default function EmployerForm({ employer }: { employer: Employer | null }) {
    const title = employer ? `Edit ${employer.name}` : 'Add employer';

    return (
        <AppLayout title={title}>
            <PageHeader title={title} />
            <Form action={employer ? `/employers/${employer.id}` : '/employers'} method={employer ? 'put' : 'post'}>
                {({ errors, processing }) => (
                    <Card>
                        <div className="grid gap-4 sm:grid-cols-2">
                            <TextField
                                label="Company name"
                                name="name"
                                required
                                defaultValue={employer?.name}
                                error={errors.name}
                            />
                            <TextField
                                label="Industry"
                                name="industry"
                                defaultValue={employer?.industry ?? ''}
                                error={errors.industry}
                            />
                            <TextField
                                label="Website"
                                name="website"
                                type="url"
                                placeholder="https://"
                                defaultValue={employer?.website ?? ''}
                                error={errors.website}
                            />
                            <TextField
                                label="Careers page"
                                name="careers_url"
                                type="url"
                                placeholder="https://"
                                defaultValue={employer?.careers_url ?? ''}
                                error={errors.careers_url}
                            />
                            <TextField
                                label="Headquarters"
                                name="headquarters"
                                defaultValue={employer?.headquarters ?? ''}
                                error={errors.headquarters}
                            />
                            <TextField
                                label="Company size"
                                name="company_size"
                                hint="If known, such as 50–200 employees."
                                defaultValue={employer?.company_size ?? ''}
                                error={errors.company_size}
                            />
                            <div className="sm:col-span-2">
                                <TextArea
                                    label="Notes"
                                    name="notes"
                                    defaultValue={employer?.notes ?? ''}
                                    error={errors.notes}
                                />
                            </div>
                        </div>
                        <div className="mt-6 flex gap-2">
                            <Button disabled={processing}>Save employer</Button>
                            <LinkButton href={employer ? `/employers/${employer.id}` : '/employers'}>Cancel</LinkButton>
                        </div>
                    </Card>
                )}
            </Form>
        </AppLayout>
    );
}
