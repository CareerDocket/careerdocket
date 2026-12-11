import { Form } from '@inertiajs/react';

import {
    Button,
    Card,
    Checkbox,
    DeleteButton,
    LinkButton,
    PageHeader,
    SelectField,
    TextArea,
    TextField,
} from '@/components/ui';
import { requirementBases } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Barrier, Choice } from '@/types';

interface Props {
    barrier: Barrier | null;
    defaults: { opportunity_id?: number | null; job_application_id?: number | null };
    today: string;
    categories: Choice[];
    opportunities: Choice[];
    applications: Choice[];
}

export default function BarrierForm({ barrier, defaults, today, categories, opportunities, applications }: Props) {
    const title = barrier ? 'Edit barrier' : 'Record an employment barrier';

    return (
        <AppLayout title={title}>
            <PageHeader
                title={title}
                description="Describe the requirement or circumstance factually. Sensitive details stay private to you and are left out of reports unless you include notes."
                actions={barrier && <DeleteButton href={`/barriers/${barrier.id}`} confirm="Remove this barrier?" />}
            />
            <Form action={barrier ? `/barriers/${barrier.id}` : '/barriers'} method={barrier ? 'put' : 'post'}>
                {({ errors, processing }) => (
                    <Card>
                        <div className="grid gap-4 sm:grid-cols-2">
                            <SelectField
                                label="Category"
                                name="barrier_category_id"
                                required
                                options={categories}
                                placeholder="Choose a category"
                                defaultValue={String(barrier?.barrier_category_id ?? '')}
                                error={errors.barrier_category_id}
                            />
                            <TextField
                                label="Date identified"
                                name="identified_on"
                                type="date"
                                required
                                defaultValue={barrier?.identified_on ?? today}
                                error={errors.identified_on}
                            />
                            <SelectField
                                label="Opportunity"
                                name="opportunity_id"
                                options={opportunities}
                                placeholder="None"
                                defaultValue={String(barrier?.opportunity_id ?? defaults.opportunity_id ?? '')}
                                error={errors.opportunity_id}
                            />
                            <SelectField
                                label="Application"
                                name="job_application_id"
                                options={applications}
                                placeholder="None"
                                hint="Choose an opportunity, an application, or both."
                                defaultValue={String(barrier?.job_application_id ?? defaults.job_application_id ?? '')}
                                error={errors.job_application_id}
                            />
                            <div className="sm:col-span-2">
                                <TextArea
                                    label="Description"
                                    name="description"
                                    required
                                    defaultValue={barrier?.description ?? ''}
                                    error={errors.description}
                                />
                            </div>
                            <TextField
                                label="Source of information"
                                name="information_source"
                                hint="For example, the posting or a recruiter call."
                                defaultValue={barrier?.information_source ?? ''}
                                error={errors.information_source}
                            />
                            <SelectField
                                label="Basis"
                                name="requirement_basis"
                                options={requirementBases}
                                defaultValue={barrier?.requirement_basis ?? 'explicit'}
                                error={errors.requirement_basis}
                            />
                            <fieldset className="flex flex-col gap-2 sm:col-span-2">
                                <legend className="mb-2 text-sm font-medium">Effect</legend>
                                <Checkbox
                                    label="Prevented me from applying"
                                    name="prevented_application"
                                    defaultChecked={barrier?.prevented_application}
                                />
                                <Checkbox
                                    label="Prevented an interview"
                                    name="prevented_interview"
                                    defaultChecked={barrier?.prevented_interview}
                                />
                                <Checkbox
                                    label="Prevented accepting employment"
                                    name="prevented_employment"
                                    defaultChecked={barrier?.prevented_employment}
                                />
                            </fieldset>
                            <TextField
                                label="Resolved on"
                                name="resolved_on"
                                type="date"
                                defaultValue={barrier?.resolved_on ?? ''}
                                error={errors.resolved_on}
                            />
                            <div className="sm:col-span-2">
                                <TextArea
                                    label="Supporting notes"
                                    name="notes"
                                    defaultValue={barrier?.notes ?? ''}
                                    error={errors.notes}
                                />
                            </div>
                        </div>
                        <div className="mt-6 flex gap-2">
                            <Button disabled={processing}>Save barrier</Button>
                            <LinkButton href="/barriers">Cancel</LinkButton>
                        </div>
                    </Card>
                )}
            </Form>
        </AppLayout>
    );
}
