import { Form, Link } from '@inertiajs/react';

import { Button, Checkbox, TextField } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';

export default function Login() {
    return (
        <AuthLayout title="Log in">
            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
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
                        <TextField
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <Checkbox label="Keep me signed in on this device" name="remember" />
                        <Button disabled={processing}>Log in</Button>
                        <div className="flex justify-between text-sm">
                            <Link href="/forgot-password" className="underline underline-offset-2">
                                Forgot your password?
                            </Link>
                            <Link href="/register" className="underline underline-offset-2">
                                Create an account
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
