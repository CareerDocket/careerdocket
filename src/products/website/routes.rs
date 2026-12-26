use laravel::head::{Head, OgImage, OgType, TwitterCard};
use laravel::prelude::*;

use super::handlers::{home, robots, sitemap};
use crate::legal;

/// A public marketing page. This list drives the routes, their head metadata and the sitemap, so a page can't be
/// published without appearing in the sitemap, or listed there without existing.
pub struct Page {
    pub path: &'static str,
    pub component: &'static str,
    pub title: &'static str,
    pub description: &'static str,
}

pub const HOME_DESCRIPTION: &str = "CareerDocket is a free, open-source and privacy-first job search tracker. Record \
     applications and employer responses, document barriers and referrals, and produce clear employment search reports.";

pub const PAGES: [Page; 12] = [
    Page {
        path: "/features",
        component: "website/Features",
        title: "Features",
        description: "Track applications, campaigns, employer responses, barriers, referrals, interviews and reminders, \
             and produce employment search reports and exports.",
    },
    Page {
        path: "/job-seekers",
        component: "website/JobSeekers",
        title: "For job seekers",
        description: "Keep your whole job search in one place, see which employers actually respond, and keep \
             control of your own records. Free for every job seeker.",
    },
    Page {
        path: "/employment-assistance",
        component: "website/EmploymentAssistance",
        title: "Employment assistance",
        description: "How job seekers can share clear, user-generated employment search reports with counselors, \
             coaches and career centers.",
    },
    Page {
        path: "/about",
        component: "website/About",
        title: "About",
        description: "CareerDocket's mission: an accessible, privacy-first employment management platform that stays \
             free for job seekers.",
    },
    Page {
        path: "/open-source",
        component: "website/OpenSource",
        title: "Free and open source",
        description: "CareerDocket is MIT licensed, free for job seekers with no premium tiers, and can be self-hosted.",
    },
    Page {
        path: "/roadmap",
        component: "website/Roadmap",
        title: "Roadmap",
        description: "What CareerDocket does today and what is planned next. Planned features are not yet available.",
    },
    Page {
        path: "/community",
        component: "website/Community",
        title: "Community",
        description: "Contribute code, documentation, accessibility feedback and ideas to CareerDocket. Responsible \
             AI-assisted contributions are welcome.",
    },
    Page {
        path: "/support",
        component: "website/Support",
        title: "Support",
        description: "Get help with CareerDocket, report a problem or a security vulnerability, and support the project.",
    },
    Page {
        path: "/faq",
        component: "website/Faq",
        title: "Frequently asked questions",
        description: "Answers about cost, privacy, data ownership, reports, self-hosting and what CareerDocket does \
             and doesn't do.",
    },
    Page {
        path: legal::PRIVACY.path,
        component: "website/PrivacyPolicy",
        title: legal::PRIVACY.title,
        description: "What information CareerDocket's hosted service keeps, why, who processes it, and how to export \
             or delete it.",
    },
    Page {
        path: legal::TERMS.path,
        component: "website/TermsOfService",
        title: legal::TERMS.title,
        description: "The terms for using CareerDocket's hosted service, which are separate from the MIT License that \
             covers its source code.",
    },
    Page {
        path: legal::SECURITY.path,
        component: "website/Security",
        title: legal::SECURITY.title,
        description: "How CareerDocket protects accounts and records, and how to report a security vulnerability \
             privately.",
    },
];

pub fn routes(route: &mut Router) {
    route.get("/robots.txt", robots::show);
    route.get("/sitemap.xml", sitemap::show);

    route.with_head(defaults()).group(|route| {
        route.get("/", home::show).with_head(
            Head::new()
                .title("Every application. Every response. Every opportunity.")
                .description(HOME_DESCRIPTION),
        );

        for page in &PAGES {
            route
                .inertia(page.path, page.component)
                .with_head(Head::new().title(page.title).description(page.description));
        }
    });
}

/// Canonical and social metadata for every public page. The product name is fixed rather than read from `APP_NAME`, so
/// titles never depend on how a configured name would need escaping. The canonical URL is the requested URL without its query; the
/// host is always the configured Website host, because only that host serves these routes (and `www` redirects).
fn defaults() -> Head {
    Head::new()
        .title_template("%s · CareerDocket")
        .canonical()
        .og_type(OgType::Website)
        .og_site_name("CareerDocket")
        .og_image(
            OgImage::new("/images/website/social-card.png")
                .alt("The CareerDocket dashboard showing a fictional job search")
                .size(1200, 630),
        )
        .twitter_card(TwitterCard::SummaryLargeImage)
}
