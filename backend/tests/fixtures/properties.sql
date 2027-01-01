-- Disposable PostgreSQL session only. No shared migrations.
CREATE EXTENSION IF NOT EXISTS postgis;
CREATE TEMP TABLE listing_owners (id integer PRIMARY KEY);
CREATE TEMP TABLE categories (id integer PRIMARY KEY, name text UNIQUE NOT NULL);
CREATE TEMP TABLE amenities (id integer PRIMARY KEY, name text UNIQUE NOT NULL);
CREATE TEMP TABLE properties (
 id integer PRIMARY KEY,
 owner_id integer NOT NULL REFERENCES listing_owners(id),
 category_id integer NOT NULL REFERENCES categories(id),
 title text NOT NULL CHECK (length(trim(title)) > 0),
 rent_lkr integer NOT NULL CHECK (rent_lkr > 0),
 deposit_lkr integer NOT NULL CHECK (deposit_lkr >= 0),
 available boolean NOT NULL DEFAULT false,
 location geography(Point,4326) NOT NULL
);
CREATE TEMP TABLE property_amenities (
 property_id integer REFERENCES properties(id) ON DELETE CASCADE,
 amenity_id integer REFERENCES amenities(id),
 PRIMARY KEY(property_id,amenity_id)
);
