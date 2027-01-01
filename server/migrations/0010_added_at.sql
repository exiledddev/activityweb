-- When each row went live, so history can be read as the site showed it on a given day (server/src/progress.rs).
-- `recorded_at` is the build's `updated` stamp from builds.json, which a change can leave as it was, so a row the
-- sync appended can be dated days before it went live (the 11 Dec fair-test rescore is dated 7-8 Dec).
-- From now on `seed::sync` sets `added_at` on the rows it appends. Rows synced before this migration get the commit
-- time of the first builds.json change (since 9 Dec, when the file's history starts) that had their content; a row
-- whose content the file already had on 9 Dec, or that matches nothing, keeps NULL and counts from `recorded_at`.
ALTER TABLE snapshots ADD COLUMN added_at TEXT;
ALTER TABLE benchmarks ADD COLUMN added_at TEXT;

CREATE TEMP TABLE seen_snap (build_id TEXT, status TEXT, verified INTEGER, fps REAL, stability REAL, graphics REAL, story REAL, at TEXT);
INSERT INTO seen_snap VALUES
('revive','Playable',1,13.2,80.0,70.0,NULL,'2026-12-09T19:55:27Z'),
('vicious','Playable',1,13.3,75.0,80.0,NULL,'2026-12-09T19:55:27Z'),
('bandaid','Playable',1,15.9,92.0,80.0,NULL,'2026-12-09T22:18:07Z'),
('funk','Playable',1,20.2,92.0,85.0,NULL,'2026-12-10T04:56:33Z'),
('larpception','Playable',1,17.8,92.0,85.0,NULL,'2026-12-10T04:56:33Z'),
('mythical','Playable',1,18.6,92.0,85.0,NULL,'2026-12-10T04:56:33Z'),
('valkyrie','Playable',1,19.2,60.0,85.0,NULL,'2026-12-10T04:56:33Z'),
('larpception','Playable',1,17.8,92.0,71.0,NULL,'2026-12-10T05:56:28Z'),
('mythical','Playable',1,18.6,92.0,71.0,NULL,'2026-12-10T05:56:28Z'),
('bandaid','Playable',0,13.7,92.0,70.0,NULL,'2026-12-11T12:23:35Z'),
('cnf','Playable',0,20.5,76.0,71.0,NULL,'2026-12-11T12:23:35Z'),
('darner','Playable',0,14.6,80.0,85.0,NULL,'2026-12-11T12:23:35Z'),
('dilih','Playable',0,14.3,92.0,75.0,NULL,'2026-12-11T12:23:35Z'),
('foxhound','Playable',0,6.8,77.0,75.0,20.0,'2026-12-11T12:23:35Z'),
('funk','Playable',1,19.4,92.0,86.0,NULL,'2026-12-11T12:23:35Z'),
('gimzzy-3-0-update','Playable',0,18.1,80.0,82.0,NULL,'2026-12-11T12:23:35Z'),
('hyphen','Playable',0,16.3,80.0,63.0,5.0,'2026-12-11T12:23:35Z'),
('jaxe','Playable',0,15.8,76.0,74.0,NULL,'2026-12-11T12:23:35Z'),
('larpception','Playable',0,15.3,92.0,71.0,NULL,'2026-12-11T12:23:35Z'),
('larpcity','Playable',1,19.5,85.0,85.0,NULL,'2026-12-11T12:23:35Z'),
('leila','Playable',0,12.0,68.0,75.0,20.0,'2026-12-11T12:23:35Z'),
('luna','Playable',0,14.8,92.0,84.0,NULL,'2026-12-11T12:23:35Z'),
('mandy','Playable',0,12.9,69.0,83.0,20.0,'2026-12-11T12:23:35Z'),
('minixs','Playable',0,18.3,92.0,72.0,NULL,'2026-12-11T12:23:35Z'),
('miranda','Playable',0,14.6,71.0,70.0,20.0,'2026-12-11T12:23:35Z'),
('mythical','Playable',0,16.0,92.0,71.0,NULL,'2026-12-11T12:23:35Z'),
('oceandrive','Playable',1,20.9,83.0,69.0,NULL,'2026-12-11T12:23:35Z'),
('project-echidna','Playable',0,12.9,70.0,72.0,20.0,'2026-12-11T12:23:35Z'),
('revictory','Playable',0,13.8,73.0,86.0,20.0,'2026-12-11T12:23:35Z'),
('revive','Playable',0,11.4,80.0,70.0,NULL,'2026-12-11T12:23:35Z'),
('shadder','Playable',0,19.7,92.0,56.0,NULL,'2026-12-11T12:23:35Z'),
('valkyrie','Playable',0,16.5,60.0,79.0,NULL,'2026-12-11T12:23:35Z'),
('vicious','Playable',0,10.9,75.0,80.0,NULL,'2026-12-11T12:23:35Z'),
('victory-bogdy','Playable',1,21.4,78.0,75.0,NULL,'2026-12-11T12:23:35Z'),
('victory-lowmem','Playable',0,13.8,85.0,84.0,20.0,'2026-12-11T12:23:35Z'),
('victory-ma','Playable',0,12.9,80.0,82.0,20.0,'2026-12-11T12:23:35Z'),
('victory-rtx3050-4gb','Playable',0,4.3,80.0,70.0,20.0,'2026-12-11T12:23:35Z'),
('victory-xmem','Playable',0,18.9,87.0,85.0,20.0,'2026-12-11T12:23:35Z'),
('vividia','Playable',0,12.0,80.0,85.0,20.0,'2026-12-11T12:23:35Z'),
('vodka','Playable',1,22.7,72.0,78.0,NULL,'2026-12-11T12:23:35Z'),
('whiplash','In-Game',0,10.3,80.0,90.0,20.0,'2026-12-11T12:23:35Z'),
('gimzzy-3-0-update','Playable',1,17.6,80.0,75.0,NULL,'2026-12-12T06:16:37Z'),
('vodka','Playable',1,27.1,72.0,62.0,NULL,'2026-12-12T06:16:37Z'),
('vodka','Playable',1,27.1,72.0,70.0,NULL,'2026-12-12T06:19:07Z'),
('clancy-larp','Playable',1,20.9,80.0,92.0,NULL,'2026-12-12T16:48:05Z'),
('clancy-larp','Playable',1,20.9,80.0,89.0,NULL,'2026-12-12T23:52:37Z'),
('vodka','Playable',1,24.3,72.0,83.0,NULL,'2026-12-12T23:52:37Z'),
('larp-rtx','Playable',0,19.7,80.0,72.0,NULL,'2026-12-13T00:01:43Z'),
('mothercore','Playable',1,20.2,80.0,95.0,NULL,'2026-12-13T11:45:32Z'),
('mothercore','Playable',1,20.2,80.0,93.0,NULL,'2026-12-13T11:51:39Z'),
('dagorhir','Playable',0,19.1,80.0,82.0,NULL,'2026-12-14T05:26:17Z');

CREATE TEMP TABLE seen_bench (build_id TEXT, title TEXT, avg_fps REAL, total_frames INTEGER, at TEXT);
INSERT INTO seen_bench VALUES
('revive','ReVIve - another tester''s run on Linux (Proton), 9 Dec 2026 (Series S, open world)',13.2,2703,'2026-12-09T19:55:27Z'),
('vicious','VIcious Cycle v1.0 - another tester''s run of the actiVIty bench kit, 9 Dec 2026 (Series S, ray tracing off)',NULL,NULL,'2026-12-09T19:55:27Z'),
('bandaid','bandaid 1.0.7 - actiVIty bench, 9 Dec 2026 (Series S, ray tracing lowest)',15.9,NULL,'2026-12-09T22:18:07Z'),
('funk','funk-larp v1.4.1 - our bench, 10 Dec 2026 (Series S, ray tracing lowest)',20.2,5316,'2026-12-10T04:56:33Z'),
('larpception','LarpCeption v1.2.0-rea-super2 - our bench, 10 Dec 2026 (Series S, ray tracing lowest)',17.8,4729,'2026-12-10T04:56:33Z'),
('mythical','mythical - larp bcfc8bf - our bench, 10 Dec 2026 (Series S, ray tracing lowest)',18.6,4872,'2026-12-10T04:56:33Z'),
('valkyrie','Valkyrie 9ad9109 - our bench, 10 Dec 2026 (Series S, ray tracing lowest)',19.2,5032,'2026-12-10T04:56:33Z'),
('funk','funk-larp · fair test, 11 Dec 2026 (Series S)',19.4,5024,'2026-12-11T12:23:35Z'),
('larpcity','larpcity · fair test, 11 Dec 2026 (Series S)',19.5,5160,'2026-12-11T12:23:35Z'),
('oceandrive','OceanDrive · fair test, 11 Dec 2026 (Series S)',20.9,5502,'2026-12-11T12:23:35Z'),
('victory-bogdy','VIctory Bogdy · fair test, 11 Dec 2026 (Series S)',21.4,5692,'2026-12-11T12:23:35Z'),
('vodka','vodka · fair test, 11 Dec 2026 (Series S)',22.7,5828,'2026-12-11T12:23:35Z'),
('foxhound','foxhound · a tester''s fair run, 11 Dec 2026 (Series S)',18.0,5387,'2026-12-11T12:38:52Z'),
('jaxe','JAXE v2026.12.10.2 · a tester''s fair run, 11 Dec 2026 (Series S)',35.2,7641,'2026-12-11T12:38:52Z'),
('minixs','MiniXS v2.1.1-rc.4 · a tester''s fair run, 11 Dec 2026 (Series X)',35.4,10650,'2026-12-11T12:38:52Z'),
('shadder','SHADDER v9.0 · a tester''s fair run, 11 Dec 2026 (Series S)',45.8,12810,'2026-12-11T12:38:52Z'),
('vicious','VIcious Cycle v1.0 · a tester''s fair run, 11 Dec 2026 (Series S)',25.3,7672,'2026-12-11T12:38:52Z'),
('victory-lowmem','victory-lowmem · a tester''s fair run, 11 Dec 2026 (Series S)',10.5,2921,'2026-12-11T18:39:11Z'),
('foxhound','foxhound · fair run, 11 Dec 2026 (Series S)',18.0,5387,'2026-12-11T18:50:58Z'),
('funk','funk-larp · fair run, 11 Dec 2026 (Series S)',19.4,5024,'2026-12-11T18:50:58Z'),
('jaxe','JAXE · fair run, 11 Dec 2026 (Series S)',35.2,7641,'2026-12-11T18:50:58Z'),
('larpcity','larpcity · fair run, 11 Dec 2026 (Series S)',19.5,5160,'2026-12-11T18:50:58Z'),
('minixs','MiniXS · fair run, 11 Dec 2026 (Series X)',35.4,10650,'2026-12-11T18:50:58Z'),
('oceandrive','OceanDrive · fair run, 11 Dec 2026 (Series S)',20.9,5502,'2026-12-11T18:50:58Z'),
('shadder','SHADDER · fair run, 11 Dec 2026 (Series S)',45.8,12810,'2026-12-11T18:50:58Z'),
('vicious','VIcious Cycle · fair run, 11 Dec 2026 (Series S)',25.3,7672,'2026-12-11T18:50:58Z'),
('victory-bogdy','VIctory Bogdy · fair run, 11 Dec 2026 (Series S)',21.4,5692,'2026-12-11T18:50:58Z'),
('victory-lowmem','victory-lowmem · fair run, 11 Dec 2026 (Series S)',10.5,2921,'2026-12-11T18:50:58Z'),
('vodka','vodka · fair run, 11 Dec 2026 (Series S)',22.7,5828,'2026-12-11T18:50:58Z'),
('gimzzy-3-0-update','GIMZZY (4.7 update) · fair run, 12 Dec 2026 (Series S)',17.6,4395,'2026-12-12T06:16:37Z'),
('vodka','vodka · fair run, 11 Dec 2026 (Series S)',27.1,6783,'2026-12-12T06:16:37Z'),
('gimzzy-3-0-update','GIMZZY (4.7 update) · fair run, 12 Dec 2026 (Series S)',17.6,NULL,'2026-12-12T06:19:07Z'),
('vodka','vodka · fair run, 11 Dec 2026 (Series S)',27.1,NULL,'2026-12-12T06:19:07Z'),
('clancy-larp','clancy-larp · fair run, 12 Dec 2026 (Series S)',20.9,NULL,'2026-12-12T16:48:05Z'),
('victory-ma','VIctory-MA · fair run, 11 Dec 2026 (Series S)',57.6,17259,'2026-12-12T17:00:02Z'),
('victory-rtx3050-4gb','VIctory-RTX3050-4gb · fair run, 11 Dec 2026 (Series S)',5.4,1640,'2026-12-12T17:00:02Z'),
('vividia','VIvidia · fair run, 11 Dec 2026 (Series S)',57.2,17174,'2026-12-12T17:00:02Z'),
('vodka','vodka v0.7.0 · fair run, 13 Dec 2026 (Series S)',24.3,NULL,'2026-12-12T23:52:37Z'),
('larp-rtx','LarpRTX v0.2.1 · fair run, 12 Dec 2026 (Series S)',45.8,12778,'2026-12-13T00:01:43Z'),
('mothercore','mothercore · fair run, 13 Dec 2026 (Series S)',20.2,NULL,'2026-12-13T11:45:32Z'),
('dagorhir','Dagorhir v0.2.1 · fair run, 13 Dec 2026 (Series S)',44.5,13367,'2026-12-14T05:26:17Z'),
('miranda','Miranda · fair run, 13 Dec 2026 (Series S)',14.5,4372,'2026-12-14T05:26:17Z'),
('mothercore','mothercore v0.2.3 · fair run, 13 Dec 2026 (Series S)',20.2,NULL,'2026-12-14T05:26:17Z'),
('project-echidna','Project Echidna · fair run, 13 Dec 2026 (Series S)',15.4,4617,'2026-12-14T05:26:17Z'),
('victory-ma','VIctory-MA ma.2 · fair run, 11 Dec 2026 (Series S)',57.6,17259,'2026-12-14T05:26:17Z');

UPDATE snapshots SET added_at = (
    SELECT x.at FROM seen_snap x
    WHERE x.build_id = snapshots.build_id AND x.status = snapshots.status AND x.verified = snapshots.verified
      AND x.fps IS snapshots.fps AND x.stability IS snapshots.stability AND x.graphics IS snapshots.graphics AND x.story IS snapshots.story)
WHERE source = 'buildwatch-import';

UPDATE benchmarks SET added_at = (
    SELECT x.at FROM seen_bench x
    WHERE x.build_id = benchmarks.build_id AND x.title IS benchmarks.title AND x.avg_fps IS benchmarks.avg_fps
      AND x.total_frames IS benchmarks.total_frames);

UPDATE snapshots SET added_at = NULL WHERE added_at <= recorded_at;
UPDATE benchmarks SET added_at = NULL WHERE added_at <= recorded_at;

DROP TABLE seen_snap;
DROP TABLE seen_bench;
