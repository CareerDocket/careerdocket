export interface Choice {
    id: string;
    label: string;
}

export type Deployment = 'production' | 'beta' | 'staging' | 'demo' | 'local';

export interface SharedProps {
    name: string;
    status: string | null;
    auth: {
        user: {
            id: string;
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
    /** The deployment, from `CAREERDOCKET_ENVIRONMENT` (never the hostname). */
    environment: Deployment;
    /** The product serving this page, from the configured host. */
    product: 'website' | 'accounts' | 'app' | 'admin' | null;
    /** Server-generated URLs; links to another product need a full page load (`<a>`), not `<Link>`. */
    links: ProductLinks;
    /** Legal document versions (server-controlled) and this installation's operator, when configured. */
    legal: LegalProps;
    /** The server's clock, so renders stay pure and match the user's timezone. */
    clock: { now: string; today: string };
    errors: Record<string, string>;
    [key: string]: unknown;
}

/** The Terms of Service or the Privacy Policy: versioned, and approved by the maintainer before they take effect. */
export interface LegalDocument {
    title: string;
    path: string;
    version: string;
    status: 'draft' | 'approved';
    effective_on: string | null;
    updated_on: string;
}

export interface LegalProps {
    /** Unset values mean the operator hasn't provided them; never fill them in on the client. */
    operator: { name: string | null; contact: string | null };
    terms: LegalDocument;
    privacy: LegalDocument;
    security: LegalPage;
}

/** An information page, such as Security, kept up to date without versions or approval. */
export interface LegalPage {
    title: string;
    path: string;
    updated_on: string;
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
    id: string;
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
    id: string;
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
    id: string;
    employer_id: string;
    name: string;
    job_title: string | null;
    email: string | null;
    phone: string | null;
    linkedin_url: string | null;
    notes: string | null;
}

export interface Opportunity {
    id: string;
    employer_id: string;
    campaign_id: string | null;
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
    id: string;
    opportunity_id: string;
    employer_id: string;
    campaign_id: string | null;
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
    id: string;
    from_status: string | null;
    to_status: string;
    effective_at: string;
    explanation: string | null;
    created_at: string;
}

export interface Activity {
    id: string;
    kind: string;
    response_type: string;
    occurred_at: string;
    description: string | null;
    employer_contact_id: string | null;
    follow_up_action: string | null;
    follow_up_on: string | null;
    created_at: string;
    updated_at: string;
    employer_contact?: Contact | null;
}

export interface Interview {
    id: string;
    job_application_id: string;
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
    id: string;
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
    id: string;
    opportunity_id: string;
    assistance_provider_id: string | null;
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
    id: string;
    name: string;
    user_id: string | null;
}

export interface Barrier {
    id: string;
    barrier_category_id: string;
    opportunity_id: string | null;
    job_application_id: string | null;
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
    id: string;
    job_application_id: string | null;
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
        provider_id: string | null;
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

export interface ProductLinks {
    website: string;
    login: string;
    register: string;
    /** Signs in through Accounts if needed, then opens the App. */
    openApp: string;
    /** This product's sign-out endpoint, when signed in. */
    logout: string | null;
    dashboard?: string;
    jobSearchPreferences?: string;
    applicationsCsv?: string;
    applicationsXlsx?: string;
    verifyEmail?: string;
    account?: { profile: string; password: string; preferences: string; data: string; export: string };
    /** Present only for administrators; the server still authorizes every admin request. */
    admin?: string;
    /** The configured donation page, or null when none is configured (then no donation link is shown). */
    donate: string | null;
    /** Legal pages on the Website; full page loads from every other product. */
    terms: string;
    privacy: string;
    security: string;
}
