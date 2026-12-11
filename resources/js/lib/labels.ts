/** Human-readable labels for the enum values the server sends. */

const words = (value: string) => value.replaceAll('_', ' ').replace(/^./, (c) => c.toUpperCase());

export const applicationStatuses: Record<string, string> = {
    interested: 'Interested',
    preparing_application: 'Preparing application',
    applied: 'Applied',
    application_acknowledged: 'Application acknowledged',
    under_review: 'Under review',
    recruiter_contacted: 'Recruiter contacted',
    screening_scheduled: 'Screening scheduled',
    screening_completed: 'Screening completed',
    interview_scheduled: 'Interview scheduled',
    interview_completed: 'Interview completed',
    additional_interview: 'Additional interview',
    assessment_requested: 'Assessment requested',
    assessment_completed: 'Assessment completed',
    offer_received: 'Offer received',
    offer_accepted: 'Offer accepted',
    offer_declined: 'Offer declined',
    rejected: 'Rejected',
    withdrawn: 'Withdrawn',
    position_closed: 'Position closed',
    archived: 'Archived',
};

export const closedStatuses = [
    'offer_accepted',
    'offer_declined',
    'rejected',
    'withdrawn',
    'position_closed',
    'archived',
];

export const applicationMethods: Record<string, string> = {
    company_website: 'Company website',
    job_board: 'Job board',
    email: 'Email',
    in_person: 'In person',
    recruiter: 'Through a recruiter',
    agency_submission: 'Submitted by an agency',
    employee_referral: 'Employee referral',
    other: 'Other',
};

export const activityKinds: Record<string, string> = {
    application_submitted: 'Application submitted',
    automated_acknowledgment: 'Automated acknowledgment',
    human_response: 'Human response',
    email_sent: 'Email sent',
    email_received: 'Email received',
    telephone_call: 'Telephone call',
    interview_invitation: 'Interview invitation',
    interview_completed: 'Interview completed',
    follow_up_sent: 'Follow-up sent',
    assessment_requested: 'Assessment requested',
    assessment_completed: 'Assessment completed',
    document_submitted: 'Document submitted',
    status_changed: 'Status changed',
    barrier_identified: 'Barrier identified',
    offer_received: 'Offer received',
    rejection_received: 'Rejection received',
    personal_note: 'Personal note',
};

export const responseTypes: Record<string, string> = {
    human: 'Human employer communication',
    automated: 'Automated (system-generated)',
    unclassified: 'Employer communication, not yet classified',
    not_a_response: 'Not employer communication',
};

export const campaignStatuses: Record<string, string> = {
    planned: 'Planned',
    active: 'Active',
    paused: 'Paused',
    completed: 'Completed',
    archived: 'Archived',
};

export const discoveryChannels: Record<string, string> = {
    independent: 'Found independently',
    agency_referral: 'Agency referral',
    employer_referral: 'Direct employer referral',
    recruiter_initiated: 'Recruiter-initiated',
    personal_referral: 'Personal referral',
    other: 'Other',
};

export const employmentTypes: Record<string, string> = {
    full_time: 'Full-time',
    part_time: 'Part-time',
    contract: 'Contract',
    temporary: 'Temporary',
    internship: 'Internship',
    apprenticeship: 'Apprenticeship',
    seasonal: 'Seasonal',
    other: 'Other',
};

export const workplaceArrangements: Record<string, string> = {
    on_site: 'On-site',
    hybrid: 'Hybrid',
    remote: 'Remote',
    unspecified: 'Unspecified',
};

export const salaryIntervals: Record<string, string> = {
    hour: 'per hour',
    day: 'per day',
    week: 'per week',
    month: 'per month',
    year: 'per year',
};

export const requirementLevels: Record<string, string> = {
    required: 'Required',
    preferred: 'Preferred',
    not_required: 'Not required',
    unknown: 'Unknown',
};

export const requirementFields: [string, string, string][] = [
    ['education_requirement', 'Education', ''],
    ['experience_requirement', 'Experience', ''],
    ['certification_requirement', 'Certification or license', ''],
    [
        'driving_duties_requirement',
        'Driving as part of the job',
        'The duties themselves involve driving, such as deliveries or site visits.',
    ],
    ['drivers_license_requirement', "Driver's license", ''],
    ['personal_vehicle_requirement', 'Personal vehicle', 'You must supply your own vehicle for the work.'],
    [
        'commute_transportation_requirement',
        'Reliable transportation to the workplace',
        'Getting to a fixed location, which transit or rides may satisfy. On-site work doesn’t imply driving.',
    ],
    ['travel_requirement', 'Travel', ''],
    ['security_clearance_requirement', 'Security clearance', ''],
    ['work_authorization_requirement', 'Work authorization', ''],
];

export const pursuitStatuses: Record<string, string> = {
    considering: 'Considering',
    pursuing: 'Pursuing',
    not_pursuing: 'Not pursuing',
};

export const interviewKinds: Record<string, string> = {
    telephone: 'Telephone',
    video: 'Video conference',
    in_person: 'In person',
    technical_assessment: 'Technical assessment',
    panel: 'Panel interview',
    other: 'Other',
};

export const interviewStatuses: Record<string, string> = {
    scheduled: 'Scheduled',
    completed: 'Completed',
    rescheduled: 'Rescheduled',
    canceled: 'Canceled',
    employer_did_not_attend: 'Employer did not attend',
    applicant_withdrew: 'Applicant withdrew',
};

export const thankYouStatuses: Record<string, string> = {
    not_sent: 'Not sent',
    sent: 'Sent',
    not_applicable: 'Not applicable',
};

export const providerKinds: Record<string, string> = {
    vocational_rehabilitation: 'Vocational rehabilitation agency',
    placement_agency: 'Employment placement agency',
    workforce_program: 'Workforce development program',
    career_counselor: 'Career counselor',
    university_career_center: 'University career center',
    recruiter: 'Recruiter',
    job_coach: 'Job coach',
    other: 'Other',
};

export const assistanceKinds: Record<string, string> = {
    posting_identification: 'Identified job postings',
    employer_referral: 'Direct employer referral',
    resume_review: 'Resume review',
    interview_preparation: 'Interview preparation',
    job_placement: 'Direct job placement',
    job_coaching: 'Job coaching',
    training: 'Training',
    accommodation_assistance: 'Accommodation assistance',
    transportation_assistance: 'Transportation assistance',
    self_employment_assistance: 'Self-employment assistance',
    meeting: 'Meeting or check-in',
    other: 'Other',
};

export const referralSources: Record<string, string> = {
    agency: 'Agency or program',
    employer: 'Employer',
    recruiter: 'Recruiter',
    personal: 'Personal contact',
    other: 'Other',
};

export const suitabilities: Record<string, string> = {
    suitable: 'Suitable',
    unsuitable: 'Unsuitable',
    requires_clarification: 'Requires clarification',
    duplicate_opportunity: 'Duplicate opportunity',
    no_longer_available: 'No longer available',
    not_evaluated: 'Not evaluated',
};

export const requirementBases: Record<string, string> = {
    explicit: 'Stated in the posting or by the employer',
    inferred: 'My inference or observation',
};

export const reminderKinds: Record<string, string> = {
    application_deadline: 'Application deadline',
    interview: 'Interview',
    follow_up: 'Employer follow-up',
    expected_response: 'Expected response',
    assessment: 'Assessment',
    task: 'Task',
    custom: 'Custom',
};

export const reportKinds: Record<string, string> = {
    monthly_summary: 'Monthly Job Search Summary',
    application_history: 'Job Application History',
    search_activity: 'Employment Search Activity Report',
    employer_responsiveness: 'Employer Responsiveness Report',
    barriers: 'Employment Barrier Report',
    assistance_effectiveness: 'Employment Assistance Effectiveness Report',
    interview_outcomes: 'Interview and Employment Outcomes Report',
    campaign_summary: 'Campaign Summary Report',
};

export const reportSections: Record<string, string> = {
    summary: 'Summary metrics',
    responsiveness: 'Employer responsiveness',
    applications: 'Applications',
    activity: 'Activity history',
    interviews: 'Interviews',
    barriers: 'Employment barriers',
    referrals: 'Referrals and assistance',
    not_pursued: 'Opportunities not pursued',
    sources: 'Application sources',
    definitions: 'Metric definitions',
};

export function label(map: Record<string, string>, value: string | null | undefined): string {
    if (!value) return '—';
    return map[value] ?? words(value);
}
