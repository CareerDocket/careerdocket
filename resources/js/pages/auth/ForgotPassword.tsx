import { Form, Link } from '@inertiajs/react';

import { Button, TextField } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';

export default function ForgotPassword() {
    return (
        <AuthLayout title="Reset your password" description="Enter your email and we'll send you a reset link.">
            <Form action="/forgot-password" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <TextField
                            label="Email address"
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            error={errors.email}
                        />
                        <Button disabled={processing}>Send reset link</Button>
                        <Link href="/login" className="text-sm underline underline-offset-2">
                            Back to log in
                        </Link>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
