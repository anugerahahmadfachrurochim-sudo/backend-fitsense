CREATE TABLE public.workout_sessions (
    id text NOT NULL,
    uid text NOT NULL,
    plan_id text NOT NULL,
    started_at timestamp with time zone NOT NULL,
    completed_at timestamp with time zone NOT NULL,
    duration_minutes integer DEFAULT 0 NOT NULL,
    calories_burned double precision DEFAULT 0 NOT NULL,
    notes text,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);
ALTER TABLE ONLY public.workout_sessions
    ADD CONSTRAINT workout_sessions_pkey PRIMARY KEY (id);
CREATE INDEX idx_workout_sessions_uid_completed ON public.workout_sessions USING btree (uid, completed_at DESC);
ALTER TABLE ONLY public.workout_sessions
    ADD CONSTRAINT workout_sessions_uid_fkey FOREIGN KEY (uid) REFERENCES public.users(uid) ON DELETE CASCADE;
