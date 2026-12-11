//! Spreadsheet exports of the user's own records.

use std::path::PathBuf;

use laravel::prelude::*;
use laravel::str::Uuid;
use spatie_simple_excel::{Row, SimpleExcelWriter};

use crate::analytics::enum_key;
use crate::models::{ApplicationActivity, JobApplication, ResponseType, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Csv,
    Xlsx,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Xlsx => "xlsx",
        }
    }
}

pub const APPLICATION_COLUMNS: [&str; 16] = [
    "Application ID",
    "Employer",
    "Job title",
    "Campaign",
    "Status",
    "Submitted on",
    "Method",
    "Referral source",
    "Resume version",
    "Cover letter version",
    "First acknowledgment",
    "First human response",
    "Follow-up on",
    "Closed on",
    "Closing reason",
    "Posting URL",
];

/// One row per application, limited to the given user's records.
pub async fn application_rows(user: &User) -> laravel::Result<Vec<Vec<String>>> {
    let applications = JobApplication::query()
        .filter(JobApplication::user_id.eq(user.id))
        .with((
            JobApplication::opportunity,
            JobApplication::employer,
            JobApplication::campaign,
        ))
        .order_by(JobApplication::submitted_on.desc())
        .order_by(JobApplication::id.desc())
        .get()
        .await?;
    let activities = ApplicationActivity::query()
        .filter(ApplicationActivity::user_id.eq(user.id))
        .filter(ApplicationActivity::response_type.is_in([ResponseType::Automated, ResponseType::Human]))
        .get()
        .await?;

    let first = |id: Uuid, human: bool| {
        activities
            .iter()
            .filter(|a| a.job_application_id == id)
            .filter(|a| !human || a.response_type == ResponseType::Human)
            .map(|a| a.occurred_at)
            .min()
            .map(|t| t.to_string())
            .unwrap_or_default()
    };

    Ok(applications
        .iter()
        .map(|a| {
            vec![
                a.id.to_string(),
                a.employer.name.clone(),
                a.opportunity.title.clone(),
                a.campaign.as_ref().map(|c| c.name.clone()).unwrap_or_default(),
                enum_key(&a.status),
                a.submitted_on.map(|d| d.to_string()).unwrap_or_default(),
                enum_key(&a.method),
                a.referral_source.clone().unwrap_or_default(),
                a.resume_version.clone().unwrap_or_default(),
                a.cover_letter_version.clone().unwrap_or_default(),
                first(a.id, false),
                first(a.id, true),
                a.follow_up_on.map(|d| d.to_string()).unwrap_or_default(),
                a.closed_on.map(|d| d.to_string()).unwrap_or_default(),
                a.closing_reason.clone().unwrap_or_default(),
                a.opportunity.posting_url.clone().unwrap_or_default(),
            ]
        })
        .collect())
}

/// Writes the rows to a spreadsheet and returns its bytes.
pub async fn write(format: Format, header: &[&str], rows: Vec<Vec<String>>) -> laravel::Result<Vec<u8>> {
    let header: Vec<String> = header.iter().map(|h| (*h).to_owned()).collect();

    let bytes = tokio::task::spawn_blocking(move || -> laravel::Result<Vec<u8>> {
        let path = scratch_path(format);
        let result = (|| {
            let mut writer = SimpleExcelWriter::create_without_bom(&path)?;
            writer.add_header(&header)?;
            for row in rows {
                let cells: Vec<String> = match format {
                    Format::Csv => row.iter().map(|cell| neutralize_formula(cell)).collect(),
                    Format::Xlsx => row,
                };
                writer.add_row(Row::new(cells))?;
            }
            writer.close()?;

            Ok(std::fs::read(&path)?)
        })();
        let _ = std::fs::remove_file(&path);

        result
    })
    .await??;

    Ok(bytes)
}

/// Spreadsheet applications run CSV cells starting with these characters as formulas...
pub fn neutralize_formula(cell: &str) -> String {
    match cell.chars().next() {
        Some('=' | '+' | '-' | '@' | '\t' | '\r') => format!("'{cell}"),
        _ => cell.to_owned(),
    }
}

fn scratch_path(format: Format) -> PathBuf {
    let name = format!("careerdocket-export-{}.{}", laravel::str::uuid7(), format.extension());

    std::env::temp_dir().join(name)
}
