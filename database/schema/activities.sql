CREATE TABLE public.activities (
    id text NOT NULL,
    uid text NOT NULL,
    kind text NOT NULL,
    title text NOT NULL,
    started_at timestamp with time zone NOT NULL,
    duration_minutes integer NOT NULL,
    calories double precision DEFAULT 0 NOT NULL,
    average_heart_rate integer,
    source text DEFAULT 'manual'::text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    external_id text
);
ALTER TABLE ONLY public.activities
    ADD CONSTRAINT activities_pkey PRIMARY KEY (id);
CREATE UNIQUE INDEX idx_activities_uid_external ON public.activities USING btree (uid, external_id) WHERE (external_id IS NOT NULL);
CREATE INDEX idx_activities_uid_started ON public.activities USING btree (uid, started_at DESC);
ALTER TABLE ONLY public.activities
    ADD CONSTRAINT activities_uid_fkey FOREIGN KEY (uid) REFERENCES public.users(uid) ON DELETE CASCADE;
