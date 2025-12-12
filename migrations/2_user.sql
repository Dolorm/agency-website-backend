CREATE TABLE "user" (
    user_id uuid PRIMARY KEY DEFAULT uuid_generate_v1mc (),
    username text COLLATE "case_insensitive" UNIQUE NOT NULL,
    email text COLLATE "case_insensitive" UNIQUE NOT NULL,
    socials text NOT NULL,
    message text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz
);

