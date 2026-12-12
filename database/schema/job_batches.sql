CREATE TABLE public.job_batches (
    id character varying(36) NOT NULL,
    name character varying(255),
    total_jobs integer NOT NULL,
    pending_jobs integer NOT NULL,
    failed_jobs integer NOT NULL,
    options text NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    cancelled_at timestamp(6) without time zone,
    finished_at timestamp(6) without time zone
);
ALTER TABLE ONLY public.job_batches
    ADD CONSTRAINT job_batches_pkey PRIMARY KEY (id);
