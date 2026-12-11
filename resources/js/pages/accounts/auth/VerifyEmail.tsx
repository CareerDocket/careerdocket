import { Form, Link } from '@inertiajs/react';

import { Button } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';

export default function VerifyEmail({ email }: { email: string }) {
    return (
        <AuthLayout
            title="Verify your email"
            description={`We sent a verification link to ${email}. Open it to start using CareerDocket.`}
        >
            <Form action="/verify-email" method="post" className="flex flex-col gap-4">
                {({ processing }) => (
                    <>
                        <Button disabled={processing}>Send a new link</Button>
                        <Link href="/logout" method="post" as="button" className="text-sm underline underline-offset-2">
                            Log out
                        </Link>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
