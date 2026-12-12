CREATE TABLE public.app_text (
    id text NOT NULL,
    text_key text NOT NULL,
    page text NOT NULL,
    locale text NOT NULL,
    value text NOT NULL,
    sort_order integer DEFAULT 0 NOT NULL,
    version text DEFAULT 'app-text-v1'::text NOT NULL,
    is_active boolean DEFAULT true NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT app_text_locale_check CHECK ((locale = ANY (ARRAY['id'::text, 'en'::text])))
);
ALTER TABLE ONLY public.app_text
    ADD CONSTRAINT app_text_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.app_text
    ADD CONSTRAINT app_text_text_key_locale_key UNIQUE (text_key, locale);
CREATE INDEX idx_app_text_page_order ON public.app_text USING btree (page, sort_order, text_key);
