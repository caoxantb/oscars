use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub type Id = i64;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ceremony {
    pub id: Id,
    pub year: i32,
    pub name: String,
    pub ceremony_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AwardCategory {
    pub id: Id,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AwardInstance {
    pub id: Id,
    pub ceremony_id: Id,
    pub category_id: Id,
    pub display_name: String,
    pub display_order: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Nomination {
    pub id: Id,
    pub award_instance_id: Id,
    pub is_winner: bool,
    pub vote_percentage: Option<Decimal>,
    pub vote_count: Option<i32>,
    pub rank: Option<i32>,
    pub category_data: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Film {
    pub id: Id,
    pub tmdb_id: Option<i64>,
    pub title: String,
    pub original_title: Option<String>,
    pub custom_poster_asset: Option<String>,
    pub custom_backdrop_asset: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Person {
    pub id: Id,
    pub tmdb_id: Option<i64>,
    pub name: String,
    pub custom_profile_asset: Option<String>,
    pub custom_backdrop_asset: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NominationFilm {
    pub nomination_id: Id,
    pub film_id: Id,
    pub is_primary: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NominationPerson {
    pub nomination_id: Id,
    pub person_id: Id,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportRun {
    pub id: Id,
    pub source: String,
    pub source_checksum: Option<String>,
    pub status: String,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SourceRow {
    pub id: Id,
    pub import_run_id: Id,
    pub nomination_id: Option<Id>,
    pub source_key: String,
    pub row_number: i32,
    pub row_hash: String,
    pub raw_data: Value,
    pub observed_at: DateTime<Utc>,
}
