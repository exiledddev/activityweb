-- Gate 0 of the gate rules v4 (provenance): a build that fails it leaves the website. Nothing is deleted: the row and
-- its history stay, and the build comes back once builds.json says gate 0 no longer fails.
CREATE VIEW listed_builds AS
  SELECT * FROM builds WHERE COALESCE(json_extract(fair, '$.integrity.v4.gates.g0'), '') <> 'fail';
