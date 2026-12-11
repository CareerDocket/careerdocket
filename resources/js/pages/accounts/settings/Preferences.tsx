import { Form, usePage } from '@inertiajs/react';

import { Button, Card, SelectField, TextField } from '@/components/ui';
import AccountsLayout from '@/layouts/AccountsLayout';
import type { SharedProps } from '@/types';

interface Preferences {
    timezone: string;
    locale: string;
    currency: string;
    date_format: string;
    appearance: string;
    preferred_employment_types: string[];
    preferred_workplace_arrangements: string[];
    target_job_titles: string[];
    follow_up_after_days: number;
    response_threshold_days: number;
    email_reminders: boolean;
    in_app_reminders: boolean;
}

const timezones = (() => {
    try {
        return Intl.supportedValuesOf('timeZone');
    } catch {
        return ['UTC'];
    }
})();

export default function PreferencesPage({ preferences }: { preferences: Preferences }) {
    const { links } = usePage<SharedProps>().props;
    const zones = Object.fromEntries(
        (timezones.includes(preferences.timezone) ? timezones : [preferences.timezone, ...timezones]).map((zone) => [
            zone,
            zone,
        ]),
    );

    return (
        <AccountsLayout title="Preferences">
            <Form action="/settings/preferences" method="put" className="flex flex-col gap-6">
                {({ errors, processing }) => (
                    <>
                        <Card title="Display">
                            <div className="grid gap-4 sm:grid-cols-2">
                                <SelectField
                                    label="Timezone"
                                    name="timezone"
                                    defaultValue={preferences.timezone}
                                    options={zones}
                                    error={errors.timezone}
                                />
                                <SelectField
                                    label="Language"
                                    name="locale"
                                    defaultValue={preferences.locale}
                                    options={{ en: 'English' }}
                                    error={errors.locale}
                                />
                                <TextField
                                    label="Currency"
                                    name="currency"
                                    defaultValue={preferences.currency}
                                    maxLength={3}
                                    hint="Three-letter code, such as USD."
                                    error={errors.currency}
                                />
                                <SelectField
                                    label="Date format in reports"
                                    name="date_format"
                                    defaultValue={preferences.date_format}
                                    options={{
                                        '%b %-d, %Y': 'Jan 5, 2027',
                                        '%Y-%m-%d': '2027-01-05',
                                        '%m/%d/%Y': '01/05/2027',
                                        '%d/%m/%Y': '05/01/2027',
                                    }}
                                    error={errors.date_format}
                                />
                                <SelectField
                                    label="Appearance"
                                    name="appearance"
                                    defaultValue={preferences.appearance}
                                    options={{ system: 'Match my system', light: 'Light', dark: 'Dark' }}
                                    error={errors.appearance}
                                />
                            </div>
                        </Card>
                        {links.jobSearchPreferences && (
                            <p className="text-sm text-slate-700 dark:text-slate-300">
                                Job search and reminder preferences are in the{' '}
                                <a href={links.jobSearchPreferences} className="underline underline-offset-2">
                                    CareerDocket app
                                </a>
                                .
                            </p>
                        )}
                        <div>
                            <Button disabled={processing}>Save preferences</Button>
                        </div>
                    </>
                )}
            </Form>
        </AccountsLayout>
    );
}
