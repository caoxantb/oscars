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

ALTER TABLE films
    ADD CONSTRAINT films_genres_array
    CHECK (genres IS NULL OR jsonb_typeof(genres) = 'array');

ALTER TABLE films
    ADD CONSTRAINT films_poster_asset_object
    CHECK (poster_asset IS NULL OR jsonb_typeof(poster_asset) = 'object');

ALTER TABLE films
    ADD CONSTRAINT films_backdrop_asset_object
    CHECK (backdrop_asset IS NULL OR jsonb_typeof(backdrop_asset) = 'object');

ALTER TABLE people
    ADD CONSTRAINT people_tmdb_gender_range
    CHECK (tmdb_gender IS NULL OR tmdb_gender BETWEEN 0 AND 3);

ALTER TABLE people
    ADD CONSTRAINT people_profile_asset_object
    CHECK (profile_asset IS NULL OR jsonb_typeof(profile_asset) = 'object');

ALTER TABLE person_citizenships
    ADD CONSTRAINT person_citizenships_country_not_blank
    CHECK (length(trim(country_code)) > 0);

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
