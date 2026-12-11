import { Form, Link, router } from '@inertiajs/react';

import { Button, Card, Cell, EmptyState, LinkButton, PageHeader, Pagination, Table, TextField } from '@/components/ui';
import { formatDate } from '@/lib/format';
import { label, requirementBases } from '@/lib/labels';
import AppLayout from '@/layouts/AppLayout';
import type { Barrier, BarrierCategory, Paginator } from '@/types';

export default function Index({
    barriers,
    categories,
}: {
    barriers: Paginator<Barrier>;
    categories: BarrierCategory[];
}) {
    return (
        <AppLayout title="Employment barriers">
            <PageHeader
                title="Employment barriers"
                description="Requirements or circumstances that kept you from pursuing otherwise suitable work. A barrier isn’t a diagnosis, and you never need to record medical information."
                actions={
                    <LinkButton href="/barriers/create" variant="primary">
                        Record a barrier
                    </LinkButton>
                }
            />
            <div className="flex flex-col gap-6">
                {barriers.data.length === 0 ? (
                    <EmptyState title="No barriers recorded" />
                ) : (
                    <>
                        <Table
                            caption="Employment barriers"
                            headers={['Identified', 'Category', 'Opportunity', 'Description', 'Basis', 'Effect', '']}
                        >
                            {barriers.data.map((barrier) => {
                                const opportunity = barrier.opportunity ?? barrier.application?.opportunity;
                                const effects = [
                                    barrier.prevented_application && 'Prevented applying',
                                    barrier.prevented_interview && 'Prevented interview',
                                    barrier.prevented_employment && 'Prevented accepting',
                                    barrier.resolved_on && `Resolved ${formatDate(barrier.resolved_on)}`,
                                ].filter(Boolean);
                                return (
                                    <tr key={barrier.id}>
                                        <Cell>{formatDate(barrier.identified_on)}</Cell>
                                        <Cell>{barrier.barrier_category?.name}</Cell>
                                        <Cell>
                                            {opportunity && (
                                                <Link
                                                    href={`/opportunities/${opportunity.id}`}
                                                    className="underline-offset-2 hover:underline"
                                                >
                                                    {opportunity.title}
                                                </Link>
                                            )}
                                        </Cell>
                                        <Cell>{barrier.description}</Cell>
                                        <Cell>{label(requirementBases, barrier.requirement_basis)}</Cell>
                                        <Cell>{effects.join(', ') || '—'}</Cell>
                                        <Cell>
                                            <Link href={`/barriers/${barrier.id}/edit`} className="underline">
                                                Edit
                                            </Link>
                                        </Cell>
                                    </tr>
                                );
                            })}
                        </Table>
                        <Pagination links={barriers.links} />
                    </>
                )}
                <Card title="Your own categories">
                    <p className="mb-4 text-sm text-slate-600 dark:text-slate-400">
                        The default categories are always available. Add your own for anything else.
                    </p>
                    {categories.length > 0 && (
                        <ul className="mb-4 flex flex-wrap gap-2">
                            {categories.map((category) => (
                                <li
                                    key={category.id}
                                    className="flex items-center gap-2 rounded-full border border-slate-300 px-3 py-1 text-sm dark:border-slate-600"
                                >
                                    {category.name}
                                    <button
                                        type="button"
                                        aria-label={`Remove category ${category.name}`}
                                        className="underline"
                                        onClick={() =>
                                            window.confirm(`Remove ${category.name}?`) &&
                                            router.delete(`/barrier-categories/${category.id}`, {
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
                        action="/barrier-categories"
                        method="post"
                        resetOnSuccess
                        options={{ preserveScroll: true }}
                        className="flex max-w-md items-end gap-2"
                    >
                        {({ errors, processing }) => (
                            <>
                                <div className="grow">
                                    <TextField
                                        label="New category"
                                        name="name"
                                        required
                                        error={errors.name ?? errors.category}
                                    />
                                </div>
                                <Button disabled={processing}>Add</Button>
                            </>
                        )}
                    </Form>
                </Card>
            </div>
        </AppLayout>
    );
}
