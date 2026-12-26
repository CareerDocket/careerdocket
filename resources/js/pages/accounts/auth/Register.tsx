import { Form, Link } from '@inertiajs/react';

import { TermsAgreement } from '@/components/TermsAgreement';
import { Button, TextField } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';

export default function Register() {
    const timezone = Intl.DateTimeFormat().resolvedOptions().timeZone;

    return (
        <AuthLayout title="Create your account" description="CareerDocket is free. Your records are private to you.">
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="timezone" value={timezone} />
                        <TextField label="Name" name="name" autoComplete="name" required error={errors.name} />
                        <TextField
                            label="Email address"
                            name="email"
                            type="email"
                            autoComplete="email"
                            required
                            error={errors.email}
                        />
                        <TextField
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            hint="At least 12 characters, including a letter and a number."
                            required
                            error={errors.password}
                        />
                        <TextField
                            label="Confirm password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                        />
                        <TermsAgreement errors={errors} action="Create account" />
                        <Button disabled={processing}>Create account</Button>
                        <p className="text-sm">
                            Already registered?{' '}
                            <Link href="/login" className="underline underline-offset-2">
                                Log in
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
