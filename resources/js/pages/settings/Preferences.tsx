import { Form } from '@inertiajs/react';

import { Button, Card, Checkbox, SelectField, TextArea, TextField } from '@/components/ui';
import { employmentTypes, workplaceArrangements } from '@/lib/labels';
import SettingsLayout from '@/layouts/SettingsLayout';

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
    const zones = Object.fromEntries(
        (timezones.includes(preferences.timezone) ? timezones : [preferences.timezone, ...timezones]).map((zone) => [
            zone,
            zone,
        ]),
    );

    return (
        <SettingsLayout title="Preferences">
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
                        <Card title="Job search">
                            <div className="grid gap-6 sm:grid-cols-2">
                                <fieldset className="flex flex-col gap-2">
                                    <legend className="mb-2 text-sm font-medium">Preferred employment types</legend>
                                    {Object.entries(employmentTypes).map(([value, text]) => (
                                        <Checkbox
                                            key={value}
                                            label={text}
                                            name="preferred_employment_types[]"
                                            value={value}
                                            defaultChecked={preferences.preferred_employment_types.includes(value)}
                                        />
                                    ))}
                                </fieldset>
                                <fieldset className="flex flex-col gap-2">
                                    <legend className="mb-2 text-sm font-medium">
                                        Preferred workplace arrangements
                                    </legend>
                                    {Object.entries(workplaceArrangements).map(([value, text]) => (
                                        <Checkbox
                                            key={value}
                                            label={text}
                                            name="preferred_workplace_arrangements[]"
                                            value={value}
                                            defaultChecked={preferences.preferred_workplace_arrangements.includes(
                                                value,
                                            )}
                                        />
                                    ))}
                                </fieldset>
                            </div>
                            <div className="mt-4">
                                <TextArea
                                    label="Target job titles"
                                    name="target_job_titles"
                                    hint="One per line."
                                    defaultValue={preferences.target_job_titles.join('\n')}
                                    error={errors.target_job_titles}
                                />
                            </div>
                        </Card>
                        <Card title="Follow-ups and responsiveness">
                            <div className="grid gap-4 sm:grid-cols-2">
                                <TextField
                                    label="Suggest a follow-up after (days)"
                                    name="follow_up_after_days"
                                    type="number"
                                    min={1}
                                    max={90}
                                    defaultValue={preferences.follow_up_after_days}
                                    error={errors.follow_up_after_days}
                                />
                                <TextField
                                    label="Employer response threshold (days)"
                                    name="response_threshold_days"
                                    type="number"
                                    min={1}
                                    max={180}
                                    hint="Applications without a human response after this many days are reported as exceeding the threshold."
                                    defaultValue={preferences.response_threshold_days}
                                    error={errors.response_threshold_days}
                                />
                            </div>
                            <div className="mt-4 flex flex-col gap-2">
                                <Checkbox
                                    label="Show reminders in CareerDocket"
                                    name="in_app_reminders"
                                    defaultChecked={preferences.in_app_reminders}
                                />
                                <Checkbox
                                    label="Email me when a reminder is due"
                                    hint="Emails contain only the reminder's title, never notes or correspondence."
                                    name="email_reminders"
                                    defaultChecked={preferences.email_reminders}
                                />
                            </div>
                        </Card>
                        <div>
                            <Button disabled={processing}>Save preferences</Button>
                        </div>
                    </>
                )}
            </Form>
        </SettingsLayout>
    );
}
