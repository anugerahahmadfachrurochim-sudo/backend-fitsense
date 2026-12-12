CREATE TABLE public.body_metrics (
    id text NOT NULL,
    uid text NOT NULL,
    weight_kg double precision,
    body_fat_percent double precision,
    muscle_mass_kg double precision,
    waist_cm double precision,
    measured_at timestamp with time zone NOT NULL,
    source text DEFAULT 'manual'::text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);
ALTER TABLE ONLY public.body_metrics
    ADD CONSTRAINT body_metrics_pkey PRIMARY KEY (id);
CREATE INDEX idx_body_metrics_uid_measured ON public.body_metrics USING btree (uid, measured_at DESC);
ALTER TABLE ONLY public.body_metrics
    ADD CONSTRAINT body_metrics_uid_fkey FOREIGN KEY (uid) REFERENCES public.users(uid) ON DELETE CASCADE;
