export interface FaqEntry {
    question: string;
    answer: string[];
    /** Shown in the shorter list on the homepage. */
    featured?: boolean;
}

export const faq: FaqEntry[] = [
    {
        question: 'Is CareerDocket really free?',
        answer: [
            'Yes. Every job seeker feature is free, and there is no premium tier, trial or feature limit for job seekers.',
            'Donations are voluntary and never unlock features.',
        ],
        featured: true,
    },
    {
        question: 'Does CareerDocket sell or share my information?',
        answer: [
            'No. CareerDocket does not sell personal employment information, and it has no advertising, third-party analytics or trackers.',
            'Your records belong to your account. Adding an employer or a contact never gives them access. Administrators can see account names and email addresses to manage accounts, but they cannot open your applications, notes or other employment records.',
        ],
        featured: true,
    },
    {
        question: 'Can I take my data with me?',
        answer: [
            'Yes. You can download all of your data as JSON, and your applications as CSV or Excel files, whenever you like.',
            'You can also delete your account, which deletes all of your employment records. Security logs and server backups are kept only for their documented retention periods.',
        ],
        featured: true,
    },
    {
        question: 'What is the difference between an automated and a human response?',
        answer: [
            'Many employers send an automatic acknowledgment when you apply. CareerDocket records that separately from a reply written by a person, such as an interview invitation, so your response rates show how often a person actually got back to you.',
            'Silence is never counted as a rejection. It is simply recorded as no response yet.',
        ],
        featured: true,
    },
    {
        question: 'Can I share my job search activity with my counselor?',
        answer: [
            'Yes, on your terms. You generate an employment search report for the dates you choose, decide whether it includes notes and names, then print it or save it as a PDF from your browser and share it yourself. You can also export all of your applications as a CSV or Excel spreadsheet.',
            'Counselors do not have accounts or access to your records. Reports are created by you and are not official government forms.',
        ],
        featured: true,
    },
    {
        question: 'Is CareerDocket endorsed by an employment agency?',
        answer: [
            'No. CareerDocket is independent community software. It is not affiliated with or endorsed by Michigan Rehabilitation Services or any other government agency, workforce program or employer.',
        ],
    },
    {
        question: 'Can I host CareerDocket myself?',
        answer: [
            'Yes. CareerDocket is MIT licensed, and the repository includes a Docker image, a Docker Compose setup and self-hosting documentation.',
        ],
    },
    {
        question: 'Does CareerDocket work for employers or agencies?',
        answer: [
            'Not yet. CareerDocket is built for job seekers today. Organization accounts, an agency portal and a public API are ideas for later and are not available.',
        ],
    },
    {
        question: 'Who runs CareerDocket?',
        answer: [
            'CareerDocket is an open-source project led by its founder, with a documented path toward community governance.',
            'A nonprofit organization, CareerDocket Foundation Inc., may be established in the future. It does not exist today, and CareerDocket is not currently a registered nonprofit or 501(c)(3) organization.',
        ],
    },
    {
        question: 'Can I import my existing spreadsheet?',
        answer: [
            'Not yet. CSV and Excel import with column mapping is planned. Today you can enter records in the app and export them at any time.',
        ],
    },
    {
        question: 'How accessible is CareerDocket?',
        answer: [
            'Accessibility is a requirement, not an extra. CareerDocket targets WCAG 2.2 level AA: forms are labelled for screen readers, pages are built to work from the keyboard, status is never shown by color alone and charts come with tables.',
            'Automated accessibility checks of rendered pages are still planned, so if something is hard to use, please tell us.',
        ],
    },
];
