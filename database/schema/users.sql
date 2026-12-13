CREATE TABLE public.users (
    uid text NOT NULL,
    email text NOT NULL,
    email_verified boolean DEFAULT false NOT NULL,
    first_name text DEFAULT ''::text NOT NULL,
    middle_name text,
    last_name text DEFAULT ''::text NOT NULL,
    full_name text DEFAULT ''::text NOT NULL,
    username text,
    birth_place text,
    birth_date date,
    gender text,
    height_cm double precision,
    weight_kg double precision,
    activity_level text,
    goal text,
    locale text DEFAULT 'id'::text NOT NULL,
    units text DEFAULT 'metric'::text NOT NULL,
    bio text,
    avatar_url text,
    profile_completion integer DEFAULT 0 NOT NULL,
    profile_completed_at timestamp with time zone,
    last_login_at timestamp with time zone,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);
ALTER TABLE ONLY public.users
    ADD CONSTRAINT users_pkey PRIMARY KEY (uid);
CREATE INDEX idx_users_email ON public.users USING btree (email);
