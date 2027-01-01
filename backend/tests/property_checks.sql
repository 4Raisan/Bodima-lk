DO $$
BEGIN
 IF (SELECT count(*) FROM properties JOIN listing_owners ON listing_owners.id=properties.owner_id)<>40000 THEN
  RAISE EXCEPTION 'Missing ownership';
 END IF;
 BEGIN
  UPDATE properties SET owner_id=99 WHERE id=1;
  RAISE EXCEPTION 'Unknown owner accepted';
 EXCEPTION WHEN foreign_key_violation THEN NULL; END;
 BEGIN
  UPDATE properties SET rent_lkr=0 WHERE id=1;
  RAISE EXCEPTION 'Zero rent accepted';
 EXCEPTION WHEN check_violation THEN NULL; END;
 BEGIN
  UPDATE properties SET deposit_lkr=-1 WHERE id=1;
  RAISE EXCEPTION 'Negative deposit accepted';
 EXCEPTION WHEN check_violation THEN NULL; END;
 BEGIN
  INSERT INTO property_amenities VALUES (1,1);
  RAISE EXCEPTION 'Duplicate amenity accepted';
 EXCEPTION WHEN unique_violation THEN NULL; END;
END $$;
