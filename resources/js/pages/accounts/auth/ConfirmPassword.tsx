import { Form } from '@inertiajs/react';

import { Button, TextField } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';

export default function ConfirmPassword({ returnTo }: { returnTo: string | null }) {
    return (
        <AuthLayout
            title="Confirm your password"
            description="Administration needs your password again before it opens."
        >
            <Form action="/confirm-password" method="post" resetOnError className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        {returnTo && <input type="hidden" name="return" value={returnTo} />}
                        <TextField
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <Button disabled={processing}>Confirm</Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
