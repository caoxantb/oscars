use sqlx::{postgres::PgPool, query_as};

use crate::domain::{
    AwardCategory, AwardInstance, Ceremony, Film, Id, ImportRun, Nomination, NominationFilm,
    NominationPerson, Person, PersonCitizenship, SourceRow,
};

use super::{AwardRepository, CatalogRepository, CeremonyRepository, ImportRepository};
use super::{NominationRepository, RepositoryError};

#[derive(Clone)]
pub struct PgRepositories {
    pool: PgPool,
}

impl PgRepositories {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}

impl CeremonyRepository for PgRepositories {
    async fn list_ceremonies(&self) -> Result<Vec<Ceremony>, RepositoryError> {
        query_as!(
            Ceremony,
            r#"
            SELECT id, year, name, ceremony_date
            FROM ceremonies
            ORDER BY year
            "#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::Database)
    }

    async fn find_ceremony(&self, id: Id) -> Result<Option<Ceremony>, RepositoryError> {
        query_as!(
            Ceremony,
            r#"
            SELECT id, year, name, ceremony_date
            FROM ceremonies
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::Database)
    }
}

impl AwardRepository for PgRepositories {
    async fn list_categories(&self) -> Result<Vec<AwardCategory>, RepositoryError> {
        query_as!(
            AwardCategory,
            r#"
            SELECT id, slug, name, description
            FROM award_categories
            ORDER BY name, id
            "#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::Database)
    }

    async fn list_awards_for_ceremony(
        &self,
        ceremony_id: Id,
    ) -> Result<Vec<AwardInstance>, RepositoryError> {
        query_as!(
            AwardInstance,
            r#"
            SELECT id, ceremony_id, category_id, display_name, display_order
            FROM award_instances
            WHERE ceremony_id = $1
            ORDER BY display_order NULLS LAST, id
            "#,
            ceremony_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::Database)
    }

    async fn find_award(&self, id: Id) -> Result<Option<AwardInstance>, RepositoryError> {
        query_as!(
            AwardInstance,
            r#"
            SELECT id, ceremony_id, category_id, display_name, display_order
            FROM award_instances
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::Database)
    }
}

impl NominationRepository for PgRepositories {
    async fn list_nominations(
        &self,
        award_instance_id: Id,
    ) -> Result<Vec<Nomination>, RepositoryError> {
        query_as!(
            Nomination,
            r#"
            SELECT
                id,
                award_instance_id,
                is_winner,
                vote_percentage,
                vote_count,
                rank,
                category_data
            FROM nominations
            WHERE award_instance_id = $1
            ORDER BY rank NULLS LAST, id
            "#,
            award_instance_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::Database)
    }

    async fn list_nomination_films(
        &self,
        nomination_ids: &[Id],
    ) -> Result<Vec<NominationFilm>, RepositoryError> {
        query_as!(
            NominationFilm,
            r#"
            SELECT nomination_id, film_id, is_primary
            FROM nomination_films
            WHERE nomination_id = ANY($1)
            ORDER BY nomination_id, is_primary DESC, film_id
            "#,
            nomination_ids
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::Database)
    }

    async fn list_nomination_people(
        &self,
        nomination_ids: &[Id],
    ) -> Result<Vec<NominationPerson>, RepositoryError> {
        query_as!(
            NominationPerson,
            r#"
            SELECT nomination_id, person_id
            FROM nomination_people
            WHERE nomination_id = ANY($1)
            ORDER BY nomination_id, person_id
            "#,
            nomination_ids
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::Database)
    }
}

impl CatalogRepository for PgRepositories {
    async fn find_film(&self, id: Id) -> Result<Option<Film>, RepositoryError> {
        query_as!(
            Film,
            r#"
            SELECT
                id,
                tmdb_id,
                title,
                original_title,
                theatrical_release_date,
                runtime_minutes,
                original_language,
                spoken_language_codes,
                origin_country_codes,
                genres,
                poster_asset,
                backdrop_asset
            FROM films
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::Database)
    }

    async fn find_person(&self, id: Id) -> Result<Option<Person>, RepositoryError> {
        query_as!(
            Person,
            r#"
            SELECT
                id,
                tmdb_id,
                name,
                birthday,
                deathday,
                tmdb_gender,
                profile_asset,
                place_of_birth,
                wikidata_id
            FROM people
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::Database)
    }

    async fn list_person_citizenships(
        &self,
        person_id: Id,
    ) -> Result<Vec<PersonCitizenship>, RepositoryError> {
        query_as!(
            PersonCitizenship,
            r#"
            SELECT person_id, country_code
            FROM person_citizenships
            WHERE person_id = $1
            ORDER BY country_code
            "#,
            person_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::Database)
    }
}

impl ImportRepository for PgRepositories {
    async fn create_import_run(&self, import_run: ImportRun) -> Result<ImportRun, RepositoryError> {
        query_as!(
            ImportRun,
            r#"
            INSERT INTO import_runs (
                id,
                source,
                source_checksum,
                status,
                started_at,
                completed_at,
                error_message
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING
                id,
                source,
                source_checksum,
                status,
                started_at,
                completed_at,
                error_message
            "#,
            import_run.id,
            import_run.source,
            import_run.source_checksum,
            import_run.status,
            import_run.started_at,
            import_run.completed_at,
            import_run.error_message
        )
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::Database)
    }

    async fn save_source_row(&self, source_row: SourceRow) -> Result<SourceRow, RepositoryError> {
        query_as!(
            SourceRow,
            r#"
            INSERT INTO source_rows (
                id,
                import_run_id,
                nomination_id,
                source_key,
                row_number,
                row_hash,
                raw_data,
                observed_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING
                id,
                import_run_id,
                nomination_id,
                source_key,
                row_number,
                row_hash,
                raw_data,
                observed_at
            "#,
            source_row.id,
            source_row.import_run_id,
            source_row.nomination_id,
            source_row.source_key,
            source_row.row_number,
            source_row.row_hash,
            source_row.raw_data,
            source_row.observed_at
        )
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::Database)
    }
}
