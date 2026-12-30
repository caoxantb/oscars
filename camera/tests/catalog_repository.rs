use std::error::Error;

use camera::repositories::{CatalogRepository, PgRepositories};
use chrono::NaiveDate;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn catalog_repository_loads_enrichment_fields(pool: PgPool) -> Result<(), Box<dyn Error>> {
    let film_id: i64 = sqlx::query_scalar(
        "INSERT INTO films (
            tmdb_id,
            title,
            theatrical_release_date,
            runtime_minutes,
            original_language,
            spoken_language_codes,
            origin_country_codes,
            genres,
            poster_asset,
            backdrop_asset
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        RETURNING id",
    )
    .bind(123_i64)
    .bind("Example Film")
    .bind(NaiveDate::from_ymd_opt(2026, 1, 2))
    .bind(120_i16)
    .bind("en")
    .bind(vec!["en".to_owned(), "fr".to_owned()])
    .bind(vec!["US".to_owned()])
    .bind(json!([{ "id": 18, "name": "Drama" }]))
    .bind(json!({ "provider": "tmdb", "reference": "/poster.jpg" }))
    .bind(json!({ "provider": "cloudinary", "reference": "film-backdrop" }))
    .fetch_one(&pool)
    .await?;

    let person_id: i64 = sqlx::query_scalar(
        "INSERT INTO people (
            tmdb_id,
            name,
            birthday,
            tmdb_gender,
            profile_asset,
            place_of_birth,
            wikidata_id
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id",
    )
    .bind(456_i64)
    .bind("Example Person")
    .bind(NaiveDate::from_ymd_opt(1980, 3, 4))
    .bind(1_i16)
    .bind(json!({ "provider": "tmdb", "reference": "/profile.jpg" }))
    .bind("Example City")
    .bind("Q123")
    .fetch_one(&pool)
    .await?;

    sqlx::query(
        "INSERT INTO person_citizenships (person_id, country_code)
         VALUES ($1, $2)",
    )
    .bind(person_id)
    .bind("US")
    .execute(&pool)
    .await?;

    let repositories = PgRepositories::new(pool);
    let film = repositories
        .find_film(film_id)
        .await?
        .expect("film should exist");
    let person = repositories
        .find_person(person_id)
        .await?
        .expect("person should exist");
    let citizenships = repositories.list_person_citizenships(person_id).await?;

    assert_eq!(
        film.theatrical_release_date,
        NaiveDate::from_ymd_opt(2026, 1, 2)
    );
    assert_eq!(film.runtime_minutes, Some(120));
    assert_eq!(
        film.spoken_language_codes,
        Some(vec!["en".to_owned(), "fr".to_owned()])
    );
    assert_eq!(film.genres, Some(json!([{ "id": 18, "name": "Drama" }])));
    assert_eq!(person.tmdb_gender, Some(1));
    assert_eq!(person.wikidata_id.as_deref(), Some("Q123"));
    assert_eq!(citizenships[0].country_code, "US");

    Ok(())
}
