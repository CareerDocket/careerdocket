import { Form } from '@inertiajs/react';

import { Button, Card, TextField } from '@/components/ui';
import SettingsLayout from '@/layouts/SettingsLayout';

export default function Password() {
    return (
        <SettingsLayout title="Password">
            <Card title="Change password">
                <p className="mb-4 text-sm text-slate-600 dark:text-slate-400">
                    Changing your password signs you out on every other device.
                </p>
                <Form
                    action="/settings/password"
                    method="put"
                    resetOnSuccess
                    resetOnError
                    className="flex max-w-lg flex-col gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <TextField
                                label="Current password"
                                name="current_password"
                                type="password"
                                autoComplete="current-password"
                                required
                                error={errors.current_password}
                            />
                            <TextField
                                label="New password"
                                name="password"
                                type="password"
                                autoComplete="new-password"
                                hint="At least 12 characters, including a letter and a number."
                                required
                                error={errors.password}
                            />
                            <TextField
                                label="Confirm new password"
                                name="password_confirmation"
                                type="password"
                                autoComplete="new-password"
                                required
                            />
                            <div>
                                <Button disabled={processing}>Update password</Button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>
        </SettingsLayout>
    );
}
