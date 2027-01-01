CREATE INDEX listing_rent ON properties(category_id,rent_lkr) WHERE available;
CREATE INDEX listing_location ON properties USING gist(location) WHERE available;
ANALYZE properties;
DO $$
BEGIN
 IF NOT EXISTS (SELECT FROM initial_rent) OR NOT EXISTS (SELECT FROM initial_radius)
 OR ARRAY(SELECT id FROM initial_rent ORDER BY id) <> ARRAY(SELECT id FROM rent_filter ORDER BY id)
 OR ARRAY(SELECT id FROM initial_radius ORDER BY id) <> ARRAY(SELECT id FROM radius_filter ORDER BY id)
 THEN RAISE EXCEPTION 'Search result mismatch or empty fixture'; END IF;
END $$;
EXPLAIN (ANALYZE, BUFFERS) SELECT * FROM rent_filter;
EXPLAIN (ANALYZE, BUFFERS) SELECT * FROM radius_filter;
