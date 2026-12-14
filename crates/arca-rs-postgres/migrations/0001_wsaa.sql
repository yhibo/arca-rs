-- Install once in a transaction as a dedicated, non-login owner.
-- Grant runtime roles only schema USAGE and the three runtime functions.
CREATE SCHEMA arca_wsaa;
REVOKE ALL ON SCHEMA arca_wsaa FROM PUBLIC;

CREATE TABLE arca_wsaa.scopes (
    scope_key bytea PRIMARY KEY CHECK (octet_length(scope_key) = 32),
    generation bigint NOT NULL CHECK (generation BETWEEN 1 AND 4294967295),
    enabled boolean NOT NULL DEFAULT false
);

CREATE TABLE arca_wsaa.grants (
    scope_key bytea REFERENCES arca_wsaa.scopes,
    login_role name,
    principal_id uuid,
    represented_id uuid,
    PRIMARY KEY (scope_key, login_role, principal_id, represented_id)
);

-- The upper bound is arca_rs::auth::MAX_RECORD_BYTES (8 MiB).
CREATE TABLE arca_wsaa.tickets (
    scope_key bytea PRIMARY KEY REFERENCES arca_wsaa.scopes,
    sealed bytea NOT NULL CHECK (octet_length(sealed) BETWEEN 1 AND 8388608)
);

CREATE TABLE arca_wsaa.retired (
    scope_key bytea REFERENCES arca_wsaa.scopes,
    generation bigint,
    sealed bytea NOT NULL,
    retired_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (scope_key, generation)
);

-- SECURITY DEFINER keeps grants and records outside the application role.
-- SESSION_USER identifies the authenticated login even inside these functions.
CREATE FUNCTION arca_wsaa.authorized(
    k bytea, gen bigint, principal uuid, represented uuid
) RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM 1 FROM arca_wsaa.scopes AS s
        JOIN arca_wsaa.grants AS g USING (scope_key)
        WHERE s.scope_key = k AND s.enabled AND s.generation = gen
          AND g.login_role = SESSION_USER
          AND g.principal_id = principal AND g.represented_id = represented
        FOR SHARE OF s, g;
    RETURN FOUND;
END
$$;

-- Zero rows means access denied. Distinguish an absent record from an
-- invalid length without transferring an oversized value to the client.
CREATE FUNCTION arca_wsaa.read_ticket(
    k bytea, gen bigint, principal uuid, represented uuid, max_bytes integer
) RETURNS TABLE (present boolean, payload bytea)
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT arca_wsaa.authorized(k, gen, principal, represented) THEN
        RETURN;
    END IF;
    RETURN QUERY SELECT true,
        CASE WHEN octet_length(t.sealed) BETWEEN 1 AND max_bytes THEN t.sealed END
        FROM arca_wsaa.tickets AS t WHERE t.scope_key = k;
    IF NOT FOUND THEN
        RETURN QUERY SELECT false, NULL::bytea;
    END IF;
END
$$;

-- Zero rows means access denied. A single false means a lost race.
CREATE FUNCTION arca_wsaa.compare_exchange(
    k bytea, gen bigint, principal uuid, represented uuid,
    prior bytea, replacement bytea
) RETURNS SETOF boolean LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT arca_wsaa.authorized(k, gen, principal, represented) THEN
        RETURN;
    END IF;
    IF prior IS NULL THEN
        INSERT INTO arca_wsaa.tickets (scope_key, sealed) VALUES (k, replacement)
            ON CONFLICT (scope_key) DO NOTHING;
    ELSE
        UPDATE arca_wsaa.tickets SET sealed = replacement
            WHERE scope_key = k AND sealed = prior;
    END IF;
    RETURN NEXT FOUND;
END
$$;

-- Owner only, after draining workers and resolving every outstanding login.
-- An unexpected generation, an active scope or an archive conflict fails closed.
CREATE FUNCTION arca_wsaa.retire_generation(k bytea, old_generation bigint)
RETURNS bigint LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    new_generation bigint;
BEGIN
    UPDATE arca_wsaa.scopes SET generation = generation + 1
        WHERE scope_key = k AND generation = old_generation AND NOT enabled
        RETURNING generation INTO STRICT new_generation;

    WITH prior AS (
        DELETE FROM arca_wsaa.tickets WHERE scope_key = k RETURNING sealed
    )
    INSERT INTO arca_wsaa.retired (scope_key, generation, sealed)
        SELECT k, old_generation, sealed FROM prior;
    RETURN new_generation;
END
$$;

REVOKE ALL ON ALL TABLES IN SCHEMA arca_wsaa FROM PUBLIC;
REVOKE ALL ON ALL FUNCTIONS IN SCHEMA arca_wsaa FROM PUBLIC;
