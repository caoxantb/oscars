ALTER TABLE award_categories
    ADD CONSTRAINT award_categories_slug_not_blank
    CHECK (length(trim(slug)) > 0);

ALTER TABLE award_categories
    ADD CONSTRAINT award_categories_name_not_blank
    CHECK (length(trim(name)) > 0);

ALTER TABLE films
    ADD CONSTRAINT films_title_not_blank
    CHECK (length(trim(title)) > 0);

ALTER TABLE people
    ADD CONSTRAINT people_name_not_blank
    CHECK (length(trim(name)) > 0);

ALTER TABLE import_runs
    ADD CONSTRAINT import_runs_completed_after_started
    CHECK (completed_at IS NULL OR completed_at >= started_at);

ALTER TABLE source_rows
    ADD CONSTRAINT source_rows_hash_not_blank
    CHECK (length(trim(row_hash)) > 0);

CREATE UNIQUE INDEX nomination_primary_film_idx
    ON nomination_films (nomination_id)
    WHERE is_primary;

CREATE INDEX award_instances_ceremony_order_idx
    ON award_instances (ceremony_id, display_order, id);

CREATE INDEX nominations_award_winner_idx
    ON nominations (award_instance_id, is_winner, rank, id);

CREATE INDEX nomination_films_film_idx
    ON nomination_films (film_id, nomination_id);

CREATE INDEX nomination_people_person_idx
    ON nomination_people (person_id, nomination_id);

CREATE INDEX films_tmdb_id_idx
    ON films (tmdb_id)
    WHERE tmdb_id IS NOT NULL;

CREATE INDEX people_tmdb_id_idx
    ON people (tmdb_id)
    WHERE tmdb_id IS NOT NULL;
