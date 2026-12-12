CREATE TABLE public.symptom_reports (
    id text NOT NULL,
    uid text NOT NULL,
    symptom_ids jsonb DEFAULT '[]'::jsonb NOT NULL,
    severity text DEFAULT 'mild'::text NOT NULL,
    duration_days integer DEFAULT 0 NOT NULL,
    urgency text NOT NULL,
    assessment jsonb NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);
ALTER TABLE ONLY public.symptom_reports
    ADD CONSTRAINT symptom_reports_pkey PRIMARY KEY (id);
CREATE INDEX idx_symptom_reports_uid_created ON public.symptom_reports USING btree (uid, created_at DESC);
ALTER TABLE ONLY public.symptom_reports
    ADD CONSTRAINT symptom_reports_uid_fkey FOREIGN KEY (uid) REFERENCES public.users(uid) ON DELETE CASCADE;
