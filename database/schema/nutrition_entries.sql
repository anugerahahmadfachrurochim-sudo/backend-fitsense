CREATE TABLE public.nutrition_entries (
    id text NOT NULL,
    uid text NOT NULL,
    meal_type text DEFAULT 'snack'::text NOT NULL,
    name text NOT NULL,
    calories double precision DEFAULT 0 NOT NULL,
    protein_g double precision DEFAULT 0 NOT NULL,
    carbs_g double precision DEFAULT 0 NOT NULL,
    fat_g double precision DEFAULT 0 NOT NULL,
    serving_size text,
    consumed_at timestamp with time zone NOT NULL,
    source text DEFAULT 'manual'::text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);
ALTER TABLE ONLY public.nutrition_entries
    ADD CONSTRAINT nutrition_entries_pkey PRIMARY KEY (id);
CREATE INDEX idx_nutrition_uid_consumed ON public.nutrition_entries USING btree (uid, consumed_at DESC);
ALTER TABLE ONLY public.nutrition_entries
    ADD CONSTRAINT nutrition_entries_uid_fkey FOREIGN KEY (uid) REFERENCES public.users(uid) ON DELETE CASCADE;
