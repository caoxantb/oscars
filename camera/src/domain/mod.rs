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
    pub theatrical_release_date: Option<NaiveDate>,
    pub runtime_minutes: Option<i16>,
    pub original_language: Option<String>,
    pub spoken_language_codes: Option<Vec<String>>,
    pub origin_country_codes: Option<Vec<String>>,
    pub genres: Option<Value>,
    pub poster_asset: Option<Value>,
    pub backdrop_asset: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Person {
    pub id: Id,
    pub tmdb_id: Option<i64>,
    pub name: String,
    pub birthday: Option<NaiveDate>,
    pub deathday: Option<NaiveDate>,
    pub tmdb_gender: Option<i16>,
    pub profile_asset: Option<Value>,
    pub place_of_birth: Option<String>,
    pub wikidata_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonCitizenship {
    pub person_id: Id,
    pub country_code: String,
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

#[cfg(test)]
mod tests {
    use super::{Film, Person, PersonCitizenship};
    use chrono::NaiveDate;
    use serde_json::json;

    #[test]
    fn catalog_entities_include_enrichment_fields() {
        let film = Film {
            id: 1,
            tmdb_id: Some(123),
            title: "Example Film".to_owned(),
            original_title: None,
            theatrical_release_date: Some(
                NaiveDate::from_ymd_opt(2026, 1, 2).expect("date should be valid"),
            ),
            runtime_minutes: Some(120),
            original_language: Some("en".to_owned()),
            spoken_language_codes: Some(vec!["en".to_owned()]),
            origin_country_codes: Some(vec!["US".to_owned()]),
            genres: Some(json!([{ "id": 18, "name": "Drama" }])),
            poster_asset: Some(json!({
                "provider": "tmdb",
                "reference": "/poster.jpg"
            })),
            backdrop_asset: None,
        };

        let person = Person {
            id: 2,
            tmdb_id: Some(456),
            name: "Example Person".to_owned(),
            birthday: Some(NaiveDate::from_ymd_opt(1980, 3, 4).expect("date should be valid")),
            deathday: None,
            tmdb_gender: Some(1),
            profile_asset: Some(json!({
                "provider": "tmdb",
                "reference": "/profile.jpg"
            })),
            place_of_birth: Some("Example City".to_owned()),
            wikidata_id: Some("Q123".to_owned()),
        };

        let citizenship = PersonCitizenship {
            person_id: person.id,
            country_code: "US".to_owned(),
        };

        assert_eq!(film.runtime_minutes, Some(120));
        assert_eq!(person.wikidata_id.as_deref(), Some("Q123"));
        assert_eq!(citizenship.country_code, "US");
    }
}
