export interface Choice {
    id: number;
    label: string;
}

export interface SharedProps {
    name: string;
    status: string | null;
    auth: {
        user: {
            id: number;
            name: string;
            email: string;
            emailVerified: boolean;
            isAdministrator: boolean;
        } | null;
        preferences: {
            timezone: string;
            appearance: 'system' | 'light' | 'dark';
            dateFormat: string;
            currency: string;
        } | null;
    };
    errors: Record<string, string>;
    [key: string]: unknown;
}

export interface PaginationLink {
    url: string | null;
    label: string;
    active: boolean;
}

export interface Paginator<T> {
    data: T[];
    current_page: number;
    last_page: number;
    total: number;
    from: number | null;
    to: number | null;
    links: PaginationLink[];
}

export interface Campaign {
    id: number;
    name: string;
    description: string | null;
    starts_on: string;
    ends_on: string | null;
    status: string;
    goals: string | null;
    target_application_count: number | null;
    target_interview_count: number | null;
    notes: string | null;
}

export interface Employer {
    id: number;
    name: string;
    website: string | null;
    careers_url: string | null;
    industry: string | null;
    headquarters: string | null;
    company_size: string | null;
    notes: string | null;
    contacts_count?: number;
}

export interface Contact {
    id: number;
    employer_id: number;
    name: string;
    job_title: string | null;
    email: string | null;
    phone: string | null;
    linkedin_url: string | null;
    notes: string | null;
}

export interface Opportunity {
    id: number;
    employer_id: number;
    campaign_id: number | null;
    title: string;
    description: string | null;
    posting_url: string | null;
    posting_reference: string | null;
    posting_source: string | null;
    discovery_channel: string;
    discovered_on: string;
    posted_on: string | null;
    deadline_on: string | null;
    employment_type: string;
    seniority: string | null;
    workplace_arrangement: string;
    location: string | null;
    salary_min: string | null;
    salary_max: string | null;
    salary_currency: string | null;
    salary_interval: string | null;
    requirement_details: string | null;
    pursuit_status: string;
    not_pursuing_reason: string | null;
    notes: string | null;
    employer?: Employer;
    campaign?: Campaign | null;
    applications?: Application[];
    applications_count?: number;
    referrals_count?: number;
    [requirement: string]: unknown;
}

export interface Application {
    id: number;
    opportunity_id: number;
    employer_id: number;
    campaign_id: number | null;
    status: string;
    submitted_on: string | null;
    method: string;
    referral_source: string | null;
    resume_version: string | null;
    cover_letter_version: string | null;
    notes: string | null;
    expected_response_on: string | null;
    follow_up_on: string | null;
    closed_on: string | null;
    closing_reason: string | null;
    offer_details: string | null;
    reminders_enabled: boolean;
    updated_at: string;
    opportunity?: Opportunity;
    employer?: Employer;
    campaign?: Campaign | null;
}

export interface StatusChange {
    id: number;
    from_status: string | null;
    to_status: string;
    effective_at: string;
    explanation: string | null;
    created_at: string;
}

export interface Activity {
    id: number;
    kind: string;
    response_type: string;
    occurred_at: string;
    description: string | null;
    employer_contact_id: number | null;
    follow_up_action: string | null;
    follow_up_on: string | null;
    created_at: string;
    updated_at: string;
    employer_contact?: Contact | null;
}

export interface Interview {
    id: number;
    job_application_id: number;
    scheduled_at: string;
    timezone: string;
    duration_minutes: number | null;
    kind: string;
    stage: string | null;
    status: string;
    interviewers: string | null;
    location: string | null;
    meeting_url: string | null;
    preparation_notes: string | null;
    questions_asked: string | null;
    follow_up_notes: string | null;
    outcome: string | null;
    expected_response_on: string | null;
    thank_you_status: string;
    application?: Application;
}

export interface Provider {
    id: number;
    organization_name: string;
    program_name: string | null;
    kind: string;
    representative_name: string | null;
    email: string | null;
    phone: string | null;
    started_on: string | null;
    ended_on: string | null;
    notes: string | null;
    activities_count?: number;
}

export interface Referral {
    id: number;
    opportunity_id: number;
    assistance_provider_id: number | null;
    source: string;
    referring_representative: string | null;
    referred_on: string;
    suitability: string;
    not_applied_reason: string | null;
    notes: string | null;
    opportunity?: Opportunity;
    assistance_provider?: Provider | null;
}

export interface BarrierCategory {
    id: number;
    name: string;
    user_id: number | null;
}

export interface Barrier {
    id: number;
    barrier_category_id: number;
    opportunity_id: number | null;
    job_application_id: number | null;
    description: string;
    identified_on: string;
    information_source: string | null;
    requirement_basis: string;
    prevented_application: boolean;
    prevented_interview: boolean;
    prevented_employment: boolean;
    resolved_on: string | null;
    notes: string | null;
    barrier_category?: BarrierCategory;
    opportunity?: Opportunity | null;
    application?: Application | null;
}

export interface Reminder {
    id: number;
    job_application_id: number | null;
    kind: string;
    title: string;
    notes: string | null;
    due_at: string;
    completed_at: string | null;
    notified_at: string | null;
    application?: Application | null;
}

export interface Rate {
    numerator: number;
    denominator: number;
    percent: number | null;
}

export interface Durations {
    count: number;
    average_days: number | null;
    median_days: number | null;
}

export interface CountRow {
    key: string;
    label: string;
    count: number;
}

export interface Summary {
    period: { from: string; to: string; cutoff: string; timezone: string } | null;
    threshold_days: number;
    opportunities_identified: number;
    opportunities_not_pursued: number;
    applications_submitted: number;
    acknowledged: number;
    automated_only: number;
    human_responses: number;
    awaiting_within_threshold: number;
    over_threshold_without_human_response: number;
    no_human_response_after: Record<string, number>;
    closed_without_meaningful_response: number;
    interviews_invited: number;
    interviews_completed: number;
    rejections: number;
    offers: number;
    human_response_rate: Rate;
    acknowledgment_rate: Rate;
    interview_rate: Rate;
    offer_rate: Rate;
    time_to_first_acknowledgment: Durations;
    time_to_first_human_response: Durations;
    time_to_first_interview: Durations;
    status_distribution: CountRow[];
    sources: { channel: string; applications: number; human_responses: number; interviews: number; offers: number }[];
    referrals: number;
    referred_opportunities: number;
    referral_application_rate: Rate;
    providers: {
        provider_id: number | null;
        provider: string;
        referrals: number;
        referred_opportunities: number;
        applications: number;
        interviews: number;
        unsuitable: number;
        application_rate: Rate;
        interview_rate: Rate;
    }[];
    barriers: CountRow[];
    barriers_preventing_application: number;
    applications_by_week: CountRow[];
}
