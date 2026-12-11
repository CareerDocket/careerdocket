import { Form } from '@inertiajs/react';

import { Button, Card, TextField } from '@/components/ui';
import AccountsLayout from '@/layouts/AccountsLayout';

export default function Profile({
    name,
    email,
    emailVerified,
}: {
    name: string;
    email: string;
    emailVerified: boolean;
}) {
    return (
        <AccountsLayout title="Profile">
            <Card title="Profile">
                <Form action="/settings/profile" method="put" className="flex max-w-lg flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <TextField
                                label="Display name"
                                name="name"
                                defaultValue={name}
                                required
                                autoComplete="name"
                                error={errors.name}
                            />
                            <TextField
                                label="Email address"
                                name="email"
                                type="email"
                                defaultValue={email}
                                required
                                autoComplete="email"
                                hint={emailVerified ? 'Verified.' : 'Not yet verified.'}
                                error={errors.email}
                            />
                            <p className="text-xs text-slate-600 dark:text-slate-400">
                                Changing your email address requires verifying the new address.
                            </p>
                            <div>
                                <Button disabled={processing}>Save profile</Button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>
        </AccountsLayout>
    );
}
