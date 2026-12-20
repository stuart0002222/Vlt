use askama::Template;
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use chrono::{NaiveDate, Timelike, Utc};
use serde::Deserialize;
use sqlx::SqlitePool;

use super::{
    AppState,
    error::{AppError, AppResult},
};

/// Which sidebar link is highlighted.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Home,
    Documents,
    Projects,
    Inbox,
    None,
}

/// Everything the sidebar needs. Every page carries one.
pub struct Nav {
    pub active: Section,
    pub documents: i64,
    pub projects: i64,
    pub inbox: i64,
    pub tags: Vec<TagLink>,
}

pub struct TagLink {
    pub name: String,
    pub colour: String,
}

impl Nav {
    async fn load(db: &SqlitePool, active: Section) -> AppResult<Self> {
        let (documents, projects, inbox): (i64, i64, i64) = sqlx::query_as(
            "SELECT (SELECT COUNT(*) FROM documents),
                    (SELECT COUNT(*) FROM projects),
                    (SELECT COUNT(*) FROM inbox)",
        )
        .fetch_one(db)
        .await?;

        let tags = sqlx::query_as::<_, (String, String)>(
            "SELECT name, colour FROM tags ORDER BY name LIMIT 12",
        )
        .fetch_all(db)
        .await?
        .into_iter()
        .map(|(name, colour)| TagLink {
            name,
            colour: safe_colour(colour),
        })
        .collect();

        Ok(Self {
            active,
            documents,
            projects,
            inbox,
            tags,
        })
    }

    pub fn is(&self, section: Section) -> bool {
        self.active == section
    }
}

fn render(template: impl Template) -> AppResult<Response> {
    Ok(Html(template.render()?).into_response())
}

// ---------------------------------------------------------------- Home

#[derive(Template)]
#[template(path = "home.html")]
struct HomePage {
    nav: Nav,
    greeting: String,
    recent: Vec<RecentDocument>,
    projects: Vec<ProjectCard>,
}

struct RecentDocument {
    title: String,
    issuer: String,
    date: String,
    colour: String,
}

struct ProjectCard {
    slug: String,
    description: String,
    language: String,
    updated: String,
}

pub async fn home(State(state): State<AppState>) -> AppResult<Response> {
    let db = &state.db;
    let nav = Nav::load(db, Section::Home).await?;

    let recent = sqlx::query_as::<_, (String, Option<String>, Option<String>, Option<String>)>(
        "SELECT d.title, i.name, d.doc_date,
                (SELECT t.colour FROM item_tags it JOIN tags t ON t.id = it.tag_id
                  WHERE it.item_type = 'document' AND it.item_id = d.id
                  ORDER BY t.name LIMIT 1)
           FROM documents d LEFT JOIN issuers i ON i.id = d.issuer_id
          ORDER BY d.updated_at DESC LIMIT 4",
    )
    .fetch_all(db)
    .await?
    .into_iter()
    .map(|(title, issuer, date, colour)| RecentDocument {
        title,
        issuer: issuer.unwrap_or_else(|| "Unknown issuer".into()),
        date: date
            .as_deref()
            .map(uk_date)
            .unwrap_or_else(|| "No date".into()),
        colour: safe_colour(colour.unwrap_or_else(|| "#9aa4af".into())),
    })
    .collect();

    let projects = sqlx::query_as::<_, (String, String, Option<String>, String)>(
        "SELECT slug, description, language, updated_at
           FROM projects ORDER BY updated_at DESC LIMIT 3",
    )
    .fetch_all(db)
    .await?
    .into_iter()
    .map(|(slug, description, language, updated_at)| ProjectCard {
        slug,
        description,
        language: language.unwrap_or_else(|| "Files".into()),
        updated: format!("Updated {}", uk_date(&updated_at)),
    })
    .collect();

    render(HomePage {
        nav,
        greeting: greeting(
            Utc::now().with_timezone(&state.config.timezone).hour(),
            &state.config.owner_name,
        ),
        recent,
        projects,
    })
}

// ---------------------------------------------------------------- Placeholders

/// Pages that exist in the sidebar but arrive in a later build step.
#[derive(Template)]
#[template(path = "coming_soon.html")]
struct ComingSoon {
    nav: Nav,
    title: &'static str,
    message: String,
}

async fn coming_soon(
    state: &AppState,
    section: Section,
    title: &'static str,
    message: String,
) -> AppResult<Response> {
    let nav = Nav::load(&state.db, section).await?;
    render(ComingSoon {
        nav,
        title,
        message,
    })
}

pub async fn documents(State(state): State<AppState>) -> AppResult<Response> {
    coming_soon(
        &state,
        Section::Documents,
        "Documents",
        "The documents list arrives in build step 4, after login and uploads.".into(),
    )
    .await
}

pub async fn projects(State(state): State<AppState>) -> AppResult<Response> {
    coming_soon(
        &state,
        Section::Projects,
        "Projects",
        "Projects arrive in build step 9, once documents are working.".into(),
    )
    .await
}

pub async fn inbox(State(state): State<AppState>) -> AppResult<Response> {
    coming_soon(
        &state,
        Section::Inbox,
        "Inbox",
        "Uploads land here from build step 3. The rename tool joins them in step 5.".into(),
    )
    .await
}

#[derive(Deserialize)]
pub struct SearchQuery {
    #[serde(default)]
    q: String,
}

pub async fn search(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> AppResult<Response> {
    let q = query.q.trim();
    let message = if q.is_empty() {
        "Search arrives in build step 7.".to_owned()
    } else {
        format!("Search arrives in build step 7. You searched for “{q}”.")
    };
    coming_soon(&state, Section::None, "Search", message).await
}

pub async fn not_found(State(state): State<AppState>) -> Response {
    match coming_soon(
        &state,
        Section::None,
        "Page not found",
        "There's nothing at this address.".into(),
    )
    .await
    {
        Ok(page) => (StatusCode::NOT_FOUND, page).into_response(),
        Err(err) => err.into_response(),
    }
}

pub async fn healthz(State(state): State<AppState>) -> Result<&'static str, AppError> {
    sqlx::query("SELECT 1").execute(&state.db).await?;
    Ok("ok")
}

// ---------------------------------------------------------------- Helpers

fn greeting(hour: u32, name: &str) -> String {
    let part = match hour {
        5..=11 => "Good morning",
        12..=17 => "Good afternoon",
        _ => "Good evening",
    };
    format!("{part}, {name}")
}

/// `2026-06-11` (or a full timestamp) → `11/06/2026`.
fn uk_date(iso: &str) -> String {
    iso.get(..10)
        .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        .map(|d| d.format("%d/%m/%Y").to_string())
        .unwrap_or_else(|| iso.to_owned())
}

/// Colours end up in inline `style` attributes, so only allow `#rgb` / `#rrggbb`.
fn safe_colour(colour: String) -> String {
    let ok = colour.starts_with('#')
        && matches!(colour.len(), 4 | 7)
        && colour[1..].chars().all(|c| c.is_ascii_hexdigit());
    if ok { colour } else { "#9aa4af".into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_uk_format() {
        assert_eq!(uk_date("2026-06-11"), "11/06/2026");
        assert_eq!(uk_date("2023-12-05T10:00:00Z"), "05/12/2023");
        assert_eq!(uk_date("not a date"), "not a date");
    }

    #[test]
    fn greeting_follows_time_of_day() {
        assert_eq!(greeting(8, "Stuart"), "Good morning, Stuart");
        assert_eq!(greeting(14, "Stuart"), "Good afternoon, Stuart");
        assert_eq!(greeting(0, "Stuart"), "Good evening, Stuart");
    }

    #[test]
    fn colours_are_checked() {
        assert_eq!(safe_colour("#7dd3c0".into()), "#7dd3c0");
        assert_eq!(safe_colour("red; background:url(x)".into()), "#9aa4af");
    }
}
