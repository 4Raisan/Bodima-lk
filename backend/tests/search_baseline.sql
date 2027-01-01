CREATE TEMP VIEW rent_filter AS
 SELECT id FROM properties WHERE available AND category_id=1 AND rent_lkr BETWEEN 16000 AND 16100;
CREATE TEMP VIEW radius_filter AS
 SELECT id FROM properties WHERE available AND ST_DWithin(location,ST_SetSRID(ST_MakePoint(79.9,6.9),4326)::geography,500);
CREATE TEMP TABLE initial_rent AS SELECT * FROM rent_filter;
CREATE TEMP TABLE initial_radius AS SELECT * FROM radius_filter;
EXPLAIN (ANALYZE, BUFFERS) SELECT * FROM rent_filter;
EXPLAIN (ANALYZE, BUFFERS) SELECT * FROM radius_filter;
