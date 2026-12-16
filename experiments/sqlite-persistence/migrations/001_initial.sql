CREATE TABLE profile (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0)
);
CREATE TABLE profile_skill (
    profile_id TEXT NOT NULL REFERENCES profile(id),
    skill TEXT NOT NULL CHECK (length(trim(skill)) > 0),
    PRIMARY KEY (profile_id, skill)
);
