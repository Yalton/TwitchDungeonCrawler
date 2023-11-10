CREATE TABLE players
(
    id         UUID                     DEFAULT gen_random_uuid() PRIMARY KEY,

    username   VARCHAR(16) UNIQUE                                 NOT NULL,
    email      VARCHAR(255) UNIQUE                                NOT NULL,
    pwd_hash   VARCHAR(255)                                       NOT NULL,
    pwd_salt   VARCHAR(255)                                       NOT NULL,

    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP NOT NULL,
    deleted_at TIMESTAMP WITH TIME ZONE,

    CONSTRAINT updated_after_created CHECK (updated_at >= created_at),
    CONSTRAINT deleted_after_created CHECK (deleted_at IS NULL OR deleted_at >= created_at),
    CONSTRAINT deleted_after_updated CHECK (deleted_at IS NULL OR deleted_at >= updated_at)
);

CREATE TABLE sessions
(
    session_id UUID                     DEFAULT gen_random_uuid() PRIMARY KEY,
    player_id  UUID REFERENCES players (id) ON DELETE CASCADE     NOT NULL,

    token      VARCHAR(255) UNIQUE,
    ip_address INET,
    user_agent VARCHAR(255),

    issued_at  TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP NOT NULL,
    expire_at  TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP NOT NULL,
    CONSTRAINT expire_after_issued CHECK (expire_at >= issued_at)
);

CREATE TABLE activates
(
);

CREATE TABLE heroes
(
    id         UUID                     DEFAULT gen_random_uuid() PRIMARY KEY,
    player_id  UUID REFERENCES players (id) ON DELETE CASCADE     NOT NULL,

    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP NOT NULL,
    deleted_at TIMESTAMP WITH TIME ZONE,

    CONSTRAINT updated_after_created CHECK (updated_at >= created_at),
    CONSTRAINT deleted_after_created CHECK (deleted_at IS NULL OR deleted_at >= created_at),
    CONSTRAINT deleted_after_updated CHECK (deleted_at IS NULL OR deleted_at >= updated_at)
);
