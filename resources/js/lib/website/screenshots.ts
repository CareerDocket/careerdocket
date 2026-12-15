/** Screenshots of the real application, taken with the seeded fictional demonstration account. */
export const screenshots = {
    dashboard: {
        src: '/images/website/dashboard.webp',
        width: 1424,
        height: 900,
        alt: 'The CareerDocket dashboard for a fictional job seeker: 5 applications submitted, a 20% human response rate (1 of 5), a 100% acknowledgment rate, applications by week and status distribution.',
    },
    applications: {
        src: '/images/website/applications.webp',
        width: 1424,
        height: 640,
        alt: 'A list of fictional job applications with employer, position, submission date and current status written out in words.',
    },
    report: {
        src: '/images/website/report.webp',
        width: 1040,
        height: 900,
        alt: 'A fictional monthly job search summary prepared for Riverbend Employment Services, listing opportunities identified, applications submitted, acknowledgments, human responses, interviews, referrals and employer responsiveness rates.',
    },
    barriers: {
        src: '/images/website/barriers.webp',
        width: 1424,
        height: 640,
        alt: 'A fictional employment barrier: a field technician posting that requires a personal vehicle, stated in the posting, which prevented accepting the job.',
    },
} as const;
