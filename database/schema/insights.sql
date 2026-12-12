CREATE TABLE public.insights (
    id text NOT NULL,
    uid text NOT NULL,
    category text NOT NULL,
    priority text NOT NULL,
    title text NOT NULL,
    summary text NOT NULL,
    evidence jsonb DEFAULT '[]'::jsonb NOT NULL,
    recommended_actions jsonb DEFAULT '[]'::jsonb NOT NULL,
    disclaimer text DEFAULT ''::text NOT NULL,
    model_version text DEFAULT 'rules-v1'::text NOT NULL,
    generated_at timestamp with time zone DEFAULT now() NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    locale text DEFAULT 'id'::text NOT NULL
);
ALTER TABLE ONLY public.insights
    ADD CONSTRAINT insights_pkey PRIMARY KEY (id);
CREATE INDEX idx_insights_uid_generated ON public.insights USING btree (uid, generated_at DESC);
CREATE INDEX idx_insights_uid_locale_generated ON public.insights USING btree (uid, locale, generated_at DESC);
ALTER TABLE ONLY public.insights
    ADD CONSTRAINT insights_uid_fkey FOREIGN KEY (uid) REFERENCES public.users(uid) ON DELETE CASCADE;
