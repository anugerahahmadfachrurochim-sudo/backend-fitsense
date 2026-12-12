CREATE TABLE public.health_measurements (
    id text NOT NULL,
    uid text NOT NULL,
    metric text NOT NULL,
    value double precision NOT NULL,
    unit text NOT NULL,
    source text DEFAULT 'manual'::text NOT NULL,
    recorded_at timestamp with time zone NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);
ALTER TABLE ONLY public.health_measurements
    ADD CONSTRAINT health_measurements_pkey PRIMARY KEY (id);
CREATE INDEX idx_health_measurements_uid_recorded ON public.health_measurements USING btree (uid, recorded_at DESC);
ALTER TABLE ONLY public.health_measurements
    ADD CONSTRAINT health_measurements_uid_fkey FOREIGN KEY (uid) REFERENCES public.users(uid) ON DELETE CASCADE;
