CREATE TABLE public.localized_content (
    id text NOT NULL,
    content_key text NOT NULL,
    page text NOT NULL,
    section text NOT NULL,
    content_type text NOT NULL,
    locale text NOT NULL,
    title text NOT NULL,
    subtitle text,
    body text,
    points jsonb DEFAULT '[]'::jsonb NOT NULL,
    sort_order integer DEFAULT 0 NOT NULL,
    version text DEFAULT 'settings-v1'::text NOT NULL,
    is_active boolean DEFAULT true NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT localized_content_locale_check CHECK ((locale = ANY (ARRAY['id'::text, 'en'::text])))
);
ALTER TABLE ONLY public.localized_content
    ADD CONSTRAINT localized_content_content_key_locale_key UNIQUE (content_key, locale);
ALTER TABLE ONLY public.localized_content
    ADD CONSTRAINT localized_content_pkey PRIMARY KEY (id);
CREATE INDEX idx_localized_content_page_locale_order ON public.localized_content USING btree (page, locale, sort_order, content_key);
