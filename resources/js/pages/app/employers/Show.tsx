import { Form, Link } from '@inertiajs/react';

import {
    Badge,
    Button,
    Card,
    Cell,
    DeleteButton,
    DescriptionList,
    LinkButton,
    PageHeader,
    Table,
    TextArea,
    TextField,
} from '@/components/ui';
import { formatDate } from '@/lib/format';
import { applicationStatuses, label, pursuitStatuses } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Application, Contact, Employer, Opportunity } from '@/types';

interface Props {
    employer: Employer;
    contacts: Contact[];
    opportunities: Opportunity[];
    applications: Application[];
}

export default function Show({ employer, contacts, opportunities, applications }: Props) {
    return (
        <AppLayout title={employer.name}>
            <PageHeader
                title={employer.name}
                actions={
                    <>
                        <LinkButton href={`/opportunities/create?employer_id=${employer.id}`} variant="primary">
                            Save an opportunity
                        </LinkButton>
                        <LinkButton href={`/employers/${employer.id}/edit`}>Edit</LinkButton>
                        <DeleteButton
                            href={`/employers/${employer.id}`}
                            confirm="Delete this employer? Its contacts, opportunities and applications are deleted too."
                        />
                    </>
                }
            />
            <div className="flex flex-col gap-6">
                <Card title="Details">
                    <DescriptionList
                        items={[
                            ['Industry', employer.industry],
                            ['Headquarters', employer.headquarters],
                            ['Company size', employer.company_size],
                            [
                                'Website',
                                employer.website && (
                                    <a
                                        href={employer.website}
                                        rel="noopener noreferrer"
                                        target="_blank"
                                        className="underline"
                                    >
                                        {employer.website}
                                    </a>
                                ),
                            ],
                            [
                                'Careers page',
                                employer.careers_url && (
                                    <a
                                        href={employer.careers_url}
                                        rel="noopener noreferrer"
                                        target="_blank"
                                        className="underline"
                                    >
                                        {employer.careers_url}
                                    </a>
                                ),
                            ],
                            ['Notes', employer.notes],
                        ]}
                    />
                </Card>

                <Card title="Opportunities">
                    {opportunities.length === 0 ? (
                        <p className="text-sm text-slate-600 dark:text-slate-400">
                            No opportunities saved for this employer.
                        </p>
                    ) : (
                        <Table caption="Opportunities at this employer" headers={['Title', 'Discovered', 'Decision']}>
                            {opportunities.map((opportunity) => (
                                <tr key={opportunity.id}>
                                    <Cell>
                                        <Link
                                            href={`/opportunities/${opportunity.id}`}
                                            className="underline-offset-2 hover:underline"
                                        >
                                            {opportunity.title}
                                        </Link>
                                    </Cell>
                                    <Cell>{formatDate(opportunity.discovered_on)}</Cell>
                                    <Cell>{label(pursuitStatuses, opportunity.pursuit_status)}</Cell>
                                </tr>
                            ))}
                        </Table>
                    )}
                </Card>

                <Card title="Applications">
                    {applications.length === 0 ? (
                        <p className="text-sm text-slate-600 dark:text-slate-400">No applications to this employer.</p>
                    ) : (
                        <Table caption="Applications to this employer" headers={['Position', 'Submitted', 'Status']}>
                            {applications.map((application) => (
                                <tr key={application.id}>
                                    <Cell>
                                        <Link
                                            href={`/applications/${application.id}`}
                                            className="underline-offset-2 hover:underline"
                                        >
                                            {application.opportunity?.title}
                                        </Link>
                                    </Cell>
                                    <Cell>{formatDate(application.submitted_on)}</Cell>
                                    <Cell>
                                        <Badge>{label(applicationStatuses, application.status)}</Badge>
                                    </Cell>
                                </tr>
                            ))}
                        </Table>
                    )}
                </Card>

                <Card title="Contacts">
                    {contacts.length > 0 && (
                        <ul className="mb-6 divide-y divide-slate-200 dark:divide-slate-800">
                            {contacts.map((contact) => (
                                <li
                                    key={contact.id}
                                    className="flex flex-wrap items-start justify-between gap-3 py-3 text-sm"
                                >
                                    <div>
                                        <p className="font-medium">
                                            {contact.name}
                                            {contact.job_title && (
                                                <span className="font-normal text-slate-600 dark:text-slate-400">
                                                    {' '}
                                                    · {contact.job_title}
                                                </span>
                                            )}
                                        </p>
                                        <p className="text-slate-600 dark:text-slate-400">
                                            {[contact.email, contact.phone].filter(Boolean).join(' · ')}
                                            {contact.linkedin_url && (
                                                <>
                                                    {' · '}
                                                    <a
                                                        href={contact.linkedin_url}
                                                        rel="noopener noreferrer"
                                                        target="_blank"
                                                        className="underline"
                                                    >
                                                        LinkedIn
                                                    </a>
                                                </>
                                            )}
                                        </p>
                                        {contact.notes && <p className="mt-1 whitespace-pre-line">{contact.notes}</p>}
                                    </div>
                                    <DeleteButton
                                        href={`/contacts/${contact.id}`}
                                        label="Remove"
                                        confirm={`Remove ${contact.name}?`}
                                    />
                                </li>
                            ))}
                        </ul>
                    )}
                    <h3 className="mb-3 text-sm font-semibold">Add a contact</h3>
                    <Form
                        action={`/employers/${employer.id}/contacts`}
                        method="post"
                        resetOnSuccess
                        className="grid gap-4 sm:grid-cols-2"
                    >
                        {({ errors, processing }) => (
                            <>
                                <TextField label="Name" name="name" required error={errors.name} />
                                <TextField label="Job title" name="job_title" error={errors.job_title} />
                                <TextField label="Email" name="email" type="email" error={errors.email} />
                                <TextField label="Telephone" name="phone" type="tel" error={errors.phone} />
                                <TextField
                                    label="LinkedIn URL"
                                    name="linkedin_url"
                                    type="url"
                                    error={errors.linkedin_url}
                                />
                                <div className="sm:col-span-2">
                                    <TextArea label="Notes" name="notes" rows={2} error={errors.notes} />
                                </div>
                                <div>
                                    <Button disabled={processing}>Add contact</Button>
                                </div>
                            </>
                        )}
                    </Form>
                </Card>
            </div>
        </AppLayout>
    );
}
