-- Migration 02: Add player distance statistic
-- Menyimpan total jarak tempuh pemain dalam piksel.

ALTER TABLE player_saves
ADD COLUMN distance_walked REAL NOT NULL DEFAULT 0.0;