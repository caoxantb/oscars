use thiserror::Error;

use crate::domain::{
    AwardCategory, AwardInstance, Ceremony, Film, Id, ImportRun, Nomination, NominationFilm,
    NominationPerson, Person, PersonCitizenship, SourceRow,
};

pub mod pg;
pub use pg::PgRepositories;

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("database operation failed")]
    Database(#[source] sqlx::Error),
}

#[allow(async_fn_in_trait)]
pub trait CeremonyRepository {
    async fn list_ceremonies(&self) -> Result<Vec<Ceremony>, RepositoryError>;
    async fn find_ceremony(&self, id: Id) -> Result<Option<Ceremony>, RepositoryError>;
}

#[allow(async_fn_in_trait)]
pub trait AwardRepository {
    async fn list_categories(&self) -> Result<Vec<AwardCategory>, RepositoryError>;
    async fn list_awards_for_ceremony(
        &self,
        ceremony_id: Id,
    ) -> Result<Vec<AwardInstance>, RepositoryError>;
    async fn find_award(&self, id: Id) -> Result<Option<AwardInstance>, RepositoryError>;
}

#[allow(async_fn_in_trait)]
pub trait NominationRepository {
    async fn list_nominations(
        &self,
        award_instance_id: Id,
    ) -> Result<Vec<Nomination>, RepositoryError>;
    async fn list_nomination_films(
        &self,
        nomination_ids: &[Id],
    ) -> Result<Vec<NominationFilm>, RepositoryError>;
    async fn list_nomination_people(
        &self,
        nomination_ids: &[Id],
    ) -> Result<Vec<NominationPerson>, RepositoryError>;
}

#[allow(async_fn_in_trait)]
pub trait CatalogRepository {
    async fn find_film(&self, id: Id) -> Result<Option<Film>, RepositoryError>;
    async fn find_person(&self, id: Id) -> Result<Option<Person>, RepositoryError>;
    async fn list_person_citizenships(
        &self,
        person_id: Id,
    ) -> Result<Vec<PersonCitizenship>, RepositoryError>;
}

#[allow(async_fn_in_trait)]
pub trait ImportRepository {
    async fn create_import_run(&self, import_run: ImportRun) -> Result<ImportRun, RepositoryError>;
    async fn save_source_row(&self, source_row: SourceRow) -> Result<SourceRow, RepositoryError>;
}
