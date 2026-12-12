CREATE TABLE public.health_alerts (
    id text NOT NULL,
    uid text NOT NULL,
    category text NOT NULL,
    severity text NOT NULL,
    title text NOT NULL,
    message text NOT NULL,
    recommended_action text NOT NULL,
    disclaimer text NOT NULL,
    detected_at timestamp with time zone NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);
ALTER TABLE ONLY public.health_alerts
    ADD CONSTRAINT health_alerts_pkey PRIMARY KEY (id);
CREATE INDEX idx_health_alerts_uid_detected ON public.health_alerts USING btree (uid, detected_at DESC);
ALTER TABLE ONLY public.health_alerts
    ADD CONSTRAINT health_alerts_uid_fkey FOREIGN KEY (uid) REFERENCES public.users(uid) ON DELETE CASCADE;
