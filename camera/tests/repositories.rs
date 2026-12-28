use std::error::Error;

use camera::{
    domain::{ImportRun, SourceRow},
    repositories::{
        AwardRepository, CatalogRepository, CeremonyRepository, ImportRepository,
        NominationRepository, PgRepositories, RepositoryError,
    },
};
use chrono::Utc;
use rust_decimal::Decimal;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn repositories_load_the_award_graph(pool: PgPool) -> Result<(), Box<dyn Error>> {
    let ceremony_id: i64 =
        sqlx::query_scalar("INSERT INTO ceremonies (year, name) VALUES ($1, $2) RETURNING id")
            .bind(2026_i32)
            .bind("98th Academy Awards")
            .fetch_one(&pool)
            .await?;

    let category_id: i64 = sqlx::query_scalar(
        "INSERT INTO award_categories (slug, name) VALUES ($1, $2) RETURNING id",
    )
    .bind("best-picture")
    .bind("Best Picture")
    .fetch_one(&pool)
    .await?;

    let award_id: i64 = sqlx::query_scalar(
        "INSERT INTO award_instances (ceremony_id, category_id, display_name, display_order)
         VALUES ($1, $2, $3, $4)
         RETURNING id",
    )
    .bind(ceremony_id)
    .bind(category_id)
    .bind("Best Picture")
    .bind(1_i32)
    .fetch_one(&pool)
    .await?;

    let nomination_id: i64 = sqlx::query_scalar(
        "INSERT INTO nominations (award_instance_id, is_winner, vote_percentage, vote_count, rank, category_data)
         VALUES ($1, true, $2, $3, $4, $5)
         RETURNING id",
    )
    .bind(award_id)
    .bind(Decimal::new(455, 1))
    .bind(10_i32)
    .bind(1_i32)
    .bind(json!({ "representing_country": "JP" }))
    .fetch_one(&pool)
    .await?;

    let film_id: i64 =
        sqlx::query_scalar("INSERT INTO films (tmdb_id, title) VALUES ($1, $2) RETURNING id")
            .bind(123_i64)
            .bind("Example Film")
            .fetch_one(&pool)
            .await?;

    let person_id: i64 =
        sqlx::query_scalar("INSERT INTO people (tmdb_id, name) VALUES ($1, $2) RETURNING id")
            .bind(456_i64)
            .bind("Example Person")
            .fetch_one(&pool)
            .await?;

    sqlx::query(
        "INSERT INTO nomination_films (nomination_id, film_id, is_primary)
         VALUES ($1, $2, true)",
    )
    .bind(nomination_id)
    .bind(film_id)
    .execute(&pool)
    .await?;

    sqlx::query(
        "INSERT INTO nomination_people (nomination_id, person_id)
         VALUES ($1, $2)",
    )
    .bind(nomination_id)
    .bind(person_id)
    .execute(&pool)
    .await?;

    let repositories = PgRepositories::new(pool);
    let ceremonies = repositories.list_ceremonies().await?;
    let awards = repositories.list_awards_for_ceremony(ceremony_id).await?;
    let nominations = repositories.list_nominations(award_id).await?;
    let films = repositories.list_nomination_films(&[nomination_id]).await?;
    let people = repositories
        .list_nomination_people(&[nomination_id])
        .await?;
    let film = repositories.find_film(film_id).await?;
    let person = repositories.find_person(person_id).await?;

    assert_eq!(ceremonies[0].year, 2026);
    assert_eq!(awards[0].display_order, Some(1));
    assert!(nominations[0].is_winner);
    assert_eq!(nominations[0].vote_percentage, Some(Decimal::new(455, 1)));
    assert_eq!(nominations[0].category_data["representing_country"], "JP");
    assert_eq!(films.len(), 1);
    assert!(films[0].is_primary);
    assert_eq!(people.len(), 1);
    assert_eq!(film.expect("film should exist").title, "Example Film");
    assert_eq!(person.expect("person should exist").name, "Example Person");

    Ok(())
}

#[sqlx::test]
async fn source_rows_reject_duplicate_keys_within_an_import(
    pool: PgPool,
) -> Result<(), Box<dyn Error>> {
    let repositories = PgRepositories::new(pool);
    let now = Utc::now();
    let import_run = ImportRun {
        id: 100,
        source: "google-sheet".to_owned(),
        source_checksum: Some("checksum".to_owned()),
        status: "running".to_owned(),
        started_at: now,
        completed_at: None,
        error_message: None,
    };

    repositories
        .create_import_run(import_run)
        .await
        .expect("import run should be stored");

    let source_row = SourceRow {
        id: 101,
        import_run_id: 100,
        nomination_id: None,
        source_key: "2026-best-picture-example".to_owned(),
        row_number: 12,
        row_hash: "hash-a".to_owned(),
        raw_data: json!({ "film": "Example Film" }),
        observed_at: now,
    };

    repositories
        .save_source_row(source_row.clone())
        .await
        .expect("first source row should be stored");

    let duplicate = repositories
        .save_source_row(SourceRow {
            id: 102,
            row_hash: "hash-b".to_owned(),
            ..source_row
        })
        .await;

    assert!(matches!(duplicate, Err(RepositoryError::Database(_))));

    Ok(())
}
