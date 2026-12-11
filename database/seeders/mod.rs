//! Fictional demonstration data, kept in its own clearly named account.
//!
//! Every name here is invented. Never seed a real person's employment records...

use laravel::db::seeder;
use laravel::model::create;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};

use crate::models::{
    ActivityKind, ApplicationActivity, ApplicationStatus, ApplicationStatusChange, AssistanceProvider, BarrierCategory,
    Campaign, DiscoveryChannel, Employer, EmploymentBarrier, Interview, InterviewStatus, JobApplication, Opportunity,
    ProviderKind, PursuitStatus, Referral, Requirement, ResponseType, Suitability, User, UserPreference,
};

pub const DEMO_EMAIL: &str = "demo@careerdocket.test";

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if User::first_where(User::email.eq(DEMO_EMAIL)).await?.is_some() {
        return Ok(());
    }

    let user = create!(User {
        name: "Demo Account (fictional data)",
        email: DEMO_EMAIL,
        email_verified_at: laravel::now(),
        password: "demo-password-123",
    })
    .await?;
    create!(UserPreference {
        user: &user,
        timezone: "America/Chicago"
    })
    .await?;

    let today = laravel::time::today();
    let day = |offset: i64| today.checked_sub(offset.days()).unwrap_or(today);
    let moment = |offset: i64| noon(day(offset));

    let campaign = create!(Campaign {
        user: &user,
        name: "Winter IT support search",
        starts_on: day(60),
        target_application_count: 40,
        target_interview_count: 5,
        goals: "Full-time IT support or help desk work reachable by public transit.",
    })
    .await?;
    let agency = create!(AssistanceProvider {
        user: &user,
        organization_name: "Riverbend Employment Services",
        program_name: "Job Placement Program",
        kind: ProviderKind::PlacementAgency,
        representative_name: "Alex Example",
        started_on: day(90),
    })
    .await?;

    let employers = [
        ("Northwind Logistics", "Transportation"),
        ("Fabrikam Health", "Health care"),
        ("Contoso Credit Union", "Financial services"),
        ("Tailspin Schools", "Education"),
        ("Litware Software", "Software"),
    ];

    for (index, (name, industry)) in employers.iter().enumerate() {
        let offset = 55 - (index as i64) * 9;
        let employer = create!(Employer {
            user: &user,
            name: *name,
            normalized_name: Employer::normalize_name(name),
            industry: *industry,
        })
        .await?;
        let channel = if index % 2 == 0 {
            DiscoveryChannel::Independent
        } else {
            DiscoveryChannel::AgencyReferral
        };
        let opportunity = create!(Opportunity {
            user: &user,
            employer: &employer,
            campaign: &campaign,
            title: "IT Support Specialist",
            discovery_channel: channel,
            discovered_on: day(offset + 2),
            commute_transportation_requirement: Requirement::Required,
            pursuit_status: PursuitStatus::Pursuing,
        })
        .await?;

        if channel == DiscoveryChannel::AgencyReferral {
            create!(Referral {
                user_id: user.id,
                opportunity: &opportunity,
                assistance_provider_id: agency.id,
                referred_on: day(offset + 2),
                suitability: Suitability::Suitable,
            })
            .await?;
        }

        let status = match index {
            0 => ApplicationStatus::InterviewScheduled,
            1 => ApplicationStatus::Rejected,
            _ => ApplicationStatus::Applied,
        };
        let application = create!(JobApplication {
            user: &user,
            opportunity: &opportunity,
            employer: &employer,
            campaign: &campaign,
            status,
            submitted_on: day(offset),
        })
        .await?;
        create!(ApplicationStatusChange {
            user_id: user.id,
            application: &application,
            to_status: ApplicationStatus::Applied,
            effective_at: moment(offset),
            explanation: "Application recorded.",
        })
        .await?;
        create!(ApplicationActivity {
            user_id: user.id,
            application: &application,
            kind: ActivityKind::AutomatedAcknowledgment,
            response_type: ResponseType::Automated,
            occurred_at: moment(offset),
            description: "Automatic confirmation email.",
        })
        .await?;

        if index == 0 {
            create!(ApplicationActivity {
                user_id: user.id,
                application: &application,
                kind: ActivityKind::InterviewInvitation,
                response_type: ResponseType::Human,
                occurred_at: moment(offset - 5),
                description: "Recruiter called to schedule a phone screen.",
            })
            .await?;
            create!(Interview {
                user_id: user.id,
                application: &application,
                scheduled_at: noon(today.checked_add(3.days()).unwrap_or(today)),
                timezone: "America/Chicago",
                status: InterviewStatus::Scheduled,
                stage: "Phone screen",
            })
            .await?;
        }
        if index == 1 {
            create!(ApplicationStatusChange {
                user_id: user.id,
                application: &application,
                from_status: Some(ApplicationStatus::Applied),
                to_status: ApplicationStatus::Rejected,
                effective_at: moment(offset - 12),
            })
            .await?;
        }
    }

    let employer = create!(Employer {
        user: &user,
        name: "Adventure Works Field Services",
        normalized_name: Employer::normalize_name("Adventure Works Field Services"),
    })
    .await?;
    let opportunity = create!(Opportunity {
        user: &user,
        employer: &employer,
        campaign: &campaign,
        title: "Field Technician",
        discovery_channel: DiscoveryChannel::AgencyReferral,
        discovered_on: day(20),
        driving_duties_requirement: Requirement::Required,
        personal_vehicle_requirement: Requirement::Required,
        pursuit_status: PursuitStatus::NotPursuing,
        not_pursuing_reason: "The role requires driving a personal vehicle between customer sites.",
    })
    .await?;
    create!(Referral {
        user_id: user.id,
        opportunity: &opportunity,
        assistance_provider_id: agency.id,
        referred_on: day(20),
        suitability: Suitability::Unsuitable,
        not_applied_reason: "Requires a personal vehicle.",
    })
    .await?;
    if let Some(category) = BarrierCategory::first_where(BarrierCategory::key.eq("personal_vehicle_required")).await? {
        create!(EmploymentBarrier {
            user_id: user.id,
            barrier_category: &category,
            opportunity_id: opportunity.id,
            description: "Posting requires a personal vehicle for travel between sites.",
            identified_on: day(20),
            prevented_application: true,
        })
        .await?;
    }

    Ok(())
}

fn noon(date: Date) -> Timestamp {
    crate::support::dates::at(date.at(12, 0, 0, 0), "UTC").unwrap_or_else(|_| laravel::now().timestamp())
}
