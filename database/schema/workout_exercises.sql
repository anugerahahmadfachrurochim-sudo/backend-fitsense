CREATE TABLE public.workout_exercises (
    id text NOT NULL,
    plan_id text NOT NULL,
    name text NOT NULL,
    instructions text DEFAULT ''::text NOT NULL,
    sets integer DEFAULT 0 NOT NULL,
    repetitions integer DEFAULT 0 NOT NULL,
    duration_seconds integer,
    rest_seconds integer DEFAULT 60 NOT NULL,
    sort_order integer DEFAULT 0 NOT NULL,
    name_en text,
    instructions_en text
);
ALTER TABLE ONLY public.workout_exercises
    ADD CONSTRAINT workout_exercises_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.workout_exercises
    ADD CONSTRAINT workout_exercises_plan_id_fkey FOREIGN KEY (plan_id) REFERENCES public.workout_plans(id) ON DELETE CASCADE;
