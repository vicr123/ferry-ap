CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TYPE collect_release_modes AS ENUM(
    'auto',
    'enabled',
    'auto-enabled',
    'disabled',
    'goal'
);


CREATE TYPE remaining_modes AS ENUM(
    'goal',
    'enabled',
    'disabled'
);

CREATE TYPE countdown_modes AS ENUM(
    'auto',
    'enabled',
    'disabled'
);

CREATE SCHEMA seeds;

CREATE TABLE seeds.seeds(
    id UUID DEFAULT uuidv4() PRIMARY KEY,
    creation TIMESTAMPTZ NOT NULL DEFAULT now(),
    creator UUID,
    seed_name TEXT NOT NULL,
    password TEXT,
    server_password TEXT,
    release_mode collect_release_modes NOT NULL,
    collect_mode collect_release_modes NOT NULL,
    remaining_mode remaining_modes NOT NULL,
    countdown_mode countdown_modes NOT NULL,
    hint_cost BIGINT NOT NULL,
    location_check_points BIGINT NOT NULL,
    disable_item_cheat BOOLEAN NOT NULL,
    generator_version_major BIGINT NOT NULL,
    generator_version_minor BIGINT NOT NULL,
    generator_version_build BIGINT NOT NULL
);

CREATE TABLE seeds.admins(
    seed UUID
        REFERENCES seeds.seeds(id)
        ON DELETE CASCADE,
    administrator UUID,
    PRIMARY KEY (seed, administrator)
);

CREATE TABLE seeds.datapackages(
    game TEXT,
    checksum TEXT,
    opaque_data BYTEA NOT NULL,
    PRIMARY KEY (game, checksum)
);

CREATE TABLE seeds.games(
    seed UUID
        REFERENCES seeds.seeds(id)
        ON DELETE CASCADE,
    game TEXT,
    datapackage_checksum TEXT NOT NULL,
    PRIMARY KEY (seed, game),
    CONSTRAINT fk_datapackages
        FOREIGN KEY (game, datapackage_checksum)
        REFERENCES seeds.datapackages(game, checksum)
        ON DELETE CASCADE
);

CREATE TABLE seeds.players(
    seed UUID
        REFERENCES seeds.seeds(id)
        ON DELETE CASCADE,
    number BIGINT,
    name TEXT NOT NULL,
    game TEXT NOT NULL,
    slot_data BYTEA NOT NULL,
    PRIMARY KEY (seed, number),
    CONSTRAINT fk_games
        FOREIGN KEY (seed, game)
        REFERENCES seeds.games (seed, game)
        ON DELETE CASCADE
);

CREATE TABLE seeds.player_extra_inventory(
    seed UUID,
    player_number BIGINT,
    item BIGINT NOT NULL,
    time TIMESTAMPTZ NOT NULL,
    CONSTRAINT fk_seed_players
        FOREIGN KEY (seed, player_number)
        REFERENCES seeds.players (seed, number)
        ON DELETE CASCADE
);

CREATE TABLE seeds.player_location_checks(
    seed UUID,
    sender_number BIGINT,
    sender_location BIGINT,
    receiver_number BIGINT NOT NULL,
    receiver_item BIGINT NOT NULL,
    item_flags BIGINT NOT NULL,
    PRIMARY KEY (seed, sender_number, sender_location),
    CONSTRAINT fk_sender
        FOREIGN KEY (seed, sender_number)
        REFERENCES seeds.players(seed, number)
        ON DELETE CASCADE,
    CONSTRAINT fk_receiver
        FOREIGN KEY (seed, receiver_number)
        REFERENCES seeds.players(seed, number)
        ON DELETE CASCADE
);

CREATE SCHEMA rooms;

CREATE FUNCTION generate_room_id() RETURNS BYTEA LANGUAGE plpgsql AS $$
    DECLARE
        room_count BIGINT;
    BEGIN
        SELECT COUNT(*) INTO room_count FROM rooms.rooms;
        RETURN gen_random_bytes(4);
    END
$$;

CREATE TABLE rooms.rooms(
    id BYTEA UNIQUE DEFAULT generate_room_id(),
    seed UUID
        REFERENCES seeds.seeds(id)
        ON DELETE CASCADE,
    creation TIMESTAMPTZ NOT NULL DEFAULT now(),
    creator UUID,
    password TEXT, -- hash it?
    server_password TEXT,
    release_mode collect_release_modes NOT NULL,
    collect_mode collect_release_modes NOT NULL,
    remaining_mode remaining_modes NOT NULL,
    countdown_mode countdown_modes NOT NULL,
    hint_cost BIGINT NOT NULL,
    location_check_points BIGINT NOT NULL,
    disable_item_cheat BOOLEAN NOT NULL,
    PRIMARY KEY (id, seed)
);

CREATE TABLE rooms.admins(
    room BYTEA
        REFERENCES rooms.rooms(id)
        ON DELETE CASCADE,
    administrator UUID,
    PRIMARY KEY (room, administrator)
);

CREATE TABLE rooms.players(
    room BYTEA,
    seed UUID,
    player_number BIGINT NOT NULL,
    ready BOOLEAN NOT NULL,
    goal_reached BOOLEAN NOT NULL,
    PRIMARY KEY (room, seed, player_number),
    CONSTRAINT fk_rooms
        FOREIGN KEY (room, seed)
            REFERENCES rooms.rooms(id, seed)
            ON DELETE CASCADE,
    CONSTRAINT fk_seeds_players
        FOREIGN KEY (seed, player_number)
            REFERENCES seeds.players(seed, number)
            ON DELETE CASCADE
);

CREATE TABLE rooms.location_checks(
    room BYTEA,
    seed UUID,
    sender_number BIGINT,
    sender_location BIGINT,
    time TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (room, seed, sender_number, sender_location),
    CONSTRAINT fk_rooms
        FOREIGN KEY (room, seed)
        REFERENCES rooms.rooms(id, seed)
        ON DELETE CASCADE,
    CONSTRAINT fk_seed_player_location_checks
        FOREIGN KEY (seed, sender_number, sender_location)
        REFERENCES seeds.player_location_checks(seed, sender_number, sender_location)
        ON DELETE CASCADE
);

CREATE TABLE rooms.datastorage(
    room BYTEA REFERENCES rooms.rooms(id),
    key TEXT,
    value BYTEA,
    last_editor BIGINT NOT NULL,
    PRIMARY KEY (room, key)
);

CREATE VIEW rooms.datapackages AS
    SELECT rooms.rooms.id AS room_id, games.game, datapackage_checksum, opaque_data AS datapackage_data
    FROM rooms.rooms
        JOIN seeds.seeds ON rooms.seed = seeds.id
        NATURAL JOIN seeds.games
        JOIN seeds.datapackages ON games.datapackage_checksum = datapackages.checksum AND games.game = datapackages.game;

CREATE VIEW rooms.locations AS
    SELECT rooms.id AS room_id, player_location_checks.sender_number, player_location_checks.sender_location, player_location_checks.receiver_number, player_location_checks.receiver_item, player_location_checks.item_flags, location_checks.time
    FROM rooms.rooms
        JOIN seeds.player_location_checks ON player_location_checks.seed = rooms.seed
        LEFT JOIN rooms.location_checks ON location_checks.seed = rooms.seed AND location_checks.sender_number = player_location_checks.sender_number and location_checks.sender_location = player_location_checks.sender_location;

CREATE VIEW rooms.player_inventory AS
    SELECT
        ROW_NUMBER() OVER (PARTITION BY subq.player_number, subq.room ORDER BY time) - 1 AS index,
        subq.*
    FROM
        (
            SELECT rooms.id AS room, 0 AS sender_number, 0 AS sender_location, player_number, item, 0 AS item_flags, time FROM seeds.player_extra_inventory NATURAL JOIN rooms.rooms
            UNION SELECT room_id, sender_number, sender_location, receiver_number, receiver_item, item_flags, time FROM rooms.locations
        ) AS subq
    WHERE subq.time IS NOT NULL
    ORDER BY time;
