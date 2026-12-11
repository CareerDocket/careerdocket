import { Form } from '@inertiajs/react';

import { Button, TextField } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';

export default function ResetPassword({ token, email }: { token: string; email: string }) {
    return (
        <AuthLayout title="Choose a new password">
            <Form
                action="/reset-password"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="token" value={token} />
                        <TextField
                            label="Email address"
                            name="email"
                            type="email"
                            defaultValue={email}
                            readOnly
                            autoComplete="username"
                            error={errors.email}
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
                        <Button disabled={processing}>Reset password</Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
