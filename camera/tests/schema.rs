use std::error::Error;

use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn canonical_media_and_enrichment_schema_is_present(
    pool: PgPool,
) -> Result<(), Box<dyn Error>> {
    let film_columns = sqlx::query_scalar::<_, String>(
        "SELECT column_name
         FROM information_schema.columns
         WHERE table_schema = 'public' AND table_name = 'films'",
    )
    .fetch_all(&pool)
    .await?;

    for column in [
        "theatrical_release_date",
        "runtime_minutes",
        "original_language",
        "spoken_language_codes",
        "origin_country_codes",
        "genres",
        "poster_asset",
        "backdrop_asset",
    ] {
        assert!(
            film_columns.iter().any(|value| value == column),
            "films should contain {column}"
        );
    }

    assert!(
        !film_columns
            .iter()
            .any(|value| value == "custom_poster_asset")
    );

    let person_columns = sqlx::query_scalar::<_, String>(
        "SELECT column_name
         FROM information_schema.columns
         WHERE table_schema = 'public' AND table_name = 'people'",
    )
    .fetch_all(&pool)
    .await?;

    for column in [
        "birthday",
        "deathday",
        "tmdb_gender",
        "profile_asset",
        "place_of_birth",
        "wikidata_id",
    ] {
        assert!(
            person_columns.iter().any(|value| value == column),
            "people should contain {column}"
        );
    }

    assert!(
        !person_columns
            .iter()
            .any(|value| value == "custom_profile_asset")
    );

    let citizenship_table = sqlx::query_scalar::<_, Option<String>>(
        "SELECT to_regclass('public.person_citizenships')::text",
    )
    .fetch_one(&pool)
    .await?;

    assert_eq!(
        citizenship_table.as_deref(),
        Some("person_citizenships"),
        "person citizenships should be stored in a relationship table"
    );

    Ok(())
}

#[sqlx::test]
async fn enrichment_constraints_reject_invalid_values(pool: PgPool) -> Result<(), Box<dyn Error>> {
    let invalid_gender = sqlx::query(
        "INSERT INTO people (name, tmdb_gender)
         VALUES ($1, $2)",
    )
    .bind("Invalid Gender")
    .bind(4_i16)
    .execute(&pool)
    .await;
    assert!(
        invalid_gender.is_err(),
        "TMDB gender must be between 0 and 3"
    );

    let invalid_genres = sqlx::query(
        "INSERT INTO films (title, genres)
         VALUES ($1, $2)",
    )
    .bind("Invalid Genres")
    .bind(json!({ "id": 18 }))
    .execute(&pool)
    .await;
    assert!(invalid_genres.is_err(), "genres must be a JSON array");

    let invalid_poster = sqlx::query(
        "INSERT INTO films (title, poster_asset)
         VALUES ($1, $2)",
    )
    .bind("Invalid Poster")
    .bind(json!(["/poster.jpg"]))
    .execute(&pool)
    .await;
    assert!(
        invalid_poster.is_err(),
        "poster assets must be JSON objects"
    );

    let person_id: i64 = sqlx::query_scalar("INSERT INTO people (name) VALUES ($1) RETURNING id")
        .bind("Citizenship Test")
        .fetch_one(&pool)
        .await?;
    let invalid_citizenship = sqlx::query(
        "INSERT INTO person_citizenships (person_id, country_code)
         VALUES ($1, $2)",
    )
    .bind(person_id)
    .bind(" ")
    .execute(&pool)
    .await;
    assert!(
        invalid_citizenship.is_err(),
        "citizenship country codes must not be blank"
    );

    Ok(())
}
