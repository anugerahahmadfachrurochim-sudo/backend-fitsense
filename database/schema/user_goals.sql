CREATE TABLE public.user_goals (
    uid text NOT NULL,
    daily_calorie_target integer DEFAULT 2000 NOT NULL,
    daily_active_minutes integer DEFAULT 30 NOT NULL,
    daily_step_target integer DEFAULT 8000 NOT NULL,
    weekly_workout_target integer DEFAULT 3 NOT NULL,
    target_weight_kg double precision,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);
ALTER TABLE ONLY public.user_goals
    ADD CONSTRAINT user_goals_pkey PRIMARY KEY (uid);
ALTER TABLE ONLY public.user_goals
    ADD CONSTRAINT user_goals_uid_fkey FOREIGN KEY (uid) REFERENCES public.users(uid) ON DELETE CASCADE;
