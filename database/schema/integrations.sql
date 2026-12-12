CREATE TABLE public.integrations (
    id text NOT NULL,
    uid text NOT NULL,
    provider text NOT NULL,
    external_user_id text,
    access_token text NOT NULL,
    refresh_token text,
    expires_at timestamp with time zone,
    scope text,
    connected_at timestamp with time zone DEFAULT now() NOT NULL,
    last_synced_at timestamp with time zone
);
ALTER TABLE ONLY public.integrations
    ADD CONSTRAINT integrations_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.integrations
    ADD CONSTRAINT integrations_uid_provider_key UNIQUE (uid, provider);
ALTER TABLE ONLY public.integrations
    ADD CONSTRAINT integrations_uid_fkey FOREIGN KEY (uid) REFERENCES public.users(uid) ON DELETE CASCADE;
