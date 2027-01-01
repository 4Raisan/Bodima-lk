# KAN-108 | Local search comparison

On January 1, 2027, an in-memory PGlite database with PostGIS 3.7.0 ran the temporary fixtures on 40,000 synthetic properties. Each query used the same view before and after indexing. Both sorted ID sets matched.

| Filter | Matches | Sequential scan | Bitmap scan | Partial index on available rows |
|---|---:|---:|---:|---|
| Category 1, LKR 16,000–16,100 | 34 | 4.315 ms | 0.079 ms | B-tree on category_id and rent_lkr |
| Within 500 m of 79.9 E, 6.9 N | 44 | 41.365 ms | 0.397 ms | GiST on location |

One warm local comparison gives evidence of index selection. Production latency and write overhead remain unmeasured. Repeat on the agreed schema with representative data before adopting either index.

Run fixtures/properties.sql, fixtures/listings.sql, property_checks.sql, search_baseline.sql and search_indexes.sql from backend/tests in order within a single disposable PostgreSQL session with PostGIS available. The scripts use temporary objects and may install the PostGIS extension in that test database.
