use std::error::Error;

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
