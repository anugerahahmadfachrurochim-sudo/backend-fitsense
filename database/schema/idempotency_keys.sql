CREATE TABLE public.idempotency_keys (
    uid text NOT NULL,
    idempotency_key text NOT NULL,
    request_hash text NOT NULL,
    response_body text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);
ALTER TABLE ONLY public.idempotency_keys
    ADD CONSTRAINT idempotency_keys_pkey PRIMARY KEY (uid, idempotency_key);
