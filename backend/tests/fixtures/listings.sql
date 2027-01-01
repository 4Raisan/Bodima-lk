INSERT INTO listing_owners VALUES (1),(2);
INSERT INTO categories VALUES (1,'room'),(2,'apartment');
INSERT INTO amenities VALUES (1,'wifi'),(2,'parking');
INSERT INTO properties
SELECT n,1+n%2,1+(n/5)%2,'Sample '||n,10000+n%40000,5000,n%3<>0,
 ST_SetSRID(ST_MakePoint(79.8+(n%200)*0.001,6.8+(n/200)*0.001),4326)::geography
FROM generate_series(1,40000) AS g(n);
INSERT INTO property_amenities VALUES (1,1),(1,2);
ANALYZE properties;
