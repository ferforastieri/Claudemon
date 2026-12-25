-- PostgreSQL database dump




-- Name: pg_trgm; Type: EXTENSION; Schema: -; Owner: -

CREATE EXTENSION IF NOT EXISTS pg_trgm WITH SCHEMA public;


-- Name: EXTENSION pg_trgm; Type: COMMENT; Schema: -; Owner: -

COMMENT ON EXTENSION pg_trgm IS 'text similarity measurement and index searching based on trigrams';


-- Name: vector; Type: EXTENSION; Schema: -; Owner: -

CREATE EXTENSION IF NOT EXISTS vector WITH SCHEMA public;


-- Name: EXTENSION vector; Type: COMMENT; Schema: -; Owner: -

COMMENT ON EXTENSION vector IS 'vector data type and ivfflat and hnsw access methods';




-- Name: abilities; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.abilities (
    id bigint NOT NULL,
    name character varying(255) NOT NULL
);


-- Name: abilities_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.abilities_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: abilities_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.abilities_id_seq OWNED BY public.abilities.id;


-- Name: cache; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.cache (
    key character varying(255) NOT NULL,
    value text NOT NULL,
    expiration timestamp(6) without time zone NOT NULL
);


-- Name: cache_locks; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.cache_locks (
    key character varying(255) NOT NULL,
    owner character varying(255) NOT NULL,
    expiration timestamp(6) without time zone NOT NULL
);


-- Name: card_prices; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.card_prices (
    id bigint NOT NULL,
    card_id character varying(255) NOT NULL,
    variant_id bigint NOT NULL,
    source character varying(16) NOT NULL,
    currency character varying(3) NOT NULL,
    amount double precision NOT NULL,
    observed_on character varying(10) NOT NULL,
    source_updated character varying(255)
);


-- Name: card_prices_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.card_prices_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: card_prices_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.card_prices_id_seq OWNED BY public.card_prices.id;


-- Name: card_sets; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.card_sets (
    id character varying(255) NOT NULL,
    domain character varying(16) NOT NULL,
    name character varying(255) NOT NULL,
    series_id character varying(255),
    release_date character varying(10),
    logo character varying(255),
    abbreviation character varying(32),
    card_count_official integer,
    card_count_total integer,
    source character varying(32) NOT NULL,
    source_updated_at timestamp(6) without time zone NOT NULL,
    content_hash character varying(32) NOT NULL,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone
);


-- Name: card_sync_runs; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.card_sync_runs (
    id bigint NOT NULL,
    domain character varying(16) NOT NULL,
    status character varying(16) NOT NULL,
    started_at timestamp(6) without time zone NOT NULL,
    finished_at timestamp(6) without time zone,
    sets_created integer DEFAULT 0 NOT NULL,
    sets_updated integer DEFAULT 0 NOT NULL,
    cards_created integer DEFAULT 0 NOT NULL,
    cards_updated integer DEFAULT 0 NOT NULL,
    cards_skipped integer DEFAULT 0 NOT NULL,
    snapshots_created integer DEFAULT 0 NOT NULL,
    failed_count integer DEFAULT 0 NOT NULL,
    error text
);


-- Name: card_sync_runs_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.card_sync_runs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: card_sync_runs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.card_sync_runs_id_seq OWNED BY public.card_sync_runs.id;


-- Name: card_variants; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.card_variants (
    id bigint NOT NULL,
    card_id character varying(255) NOT NULL,
    variant_key character varying(64) NOT NULL,
    source_variant_id character varying(255),
    kind character varying(32),
    subtype character varying(255),
    size character varying(32),
    stamp character varying(255),
    active boolean DEFAULT true NOT NULL
);


-- Name: card_variants_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.card_variants_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: card_variants_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.card_variants_id_seq OWNED BY public.card_variants.id;


-- Name: cards; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.cards (
    id character varying(255) NOT NULL,
    set_id character varying(255) NOT NULL,
    set_name character varying(255) NOT NULL,
    set_release_date character varying(10),
    domain character varying(16) NOT NULL,
    local_id character varying(255),
    number integer,
    name character varying(255) NOT NULL,
    image character varying(255),
    rarity character varying(255),
    category character varying(255),
    hp integer,
    types jsonb NOT NULL,
    source character varying(32) NOT NULL,
    source_updated_at timestamp(6) without time zone NOT NULL,
    content_hash character varying(32) NOT NULL,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone
);


-- Name: chat_conversations; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.chat_conversations (
    id bigint NOT NULL,
    user_id bigint NOT NULL,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone
);


-- Name: chat_conversations_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.chat_conversations_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: chat_conversations_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.chat_conversations_id_seq OWNED BY public.chat_conversations.id;


-- Name: chat_messages; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.chat_messages (
    id bigint NOT NULL,
    conversation_id bigint NOT NULL,
    role character varying(16) NOT NULL,
    content text NOT NULL,
    model character varying(255),
    prompt_tokens integer,
    completion_tokens integer,
    total_tokens integer,
    created_at timestamp(6) without time zone NOT NULL,
    citations jsonb,
    tools_used jsonb
);


-- Name: chat_messages_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.chat_messages_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: chat_messages_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.chat_messages_id_seq OWNED BY public.chat_messages.id;


-- Name: competitive_entries; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.competitive_entries (
    id bigint NOT NULL,
    usage_id bigint NOT NULL,
    kind character varying(16) NOT NULL,
    name character varying(255) NOT NULL,
    percent double precision NOT NULL,
    sort_order integer NOT NULL
);


-- Name: competitive_entries_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.competitive_entries_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: competitive_entries_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.competitive_entries_id_seq OWNED BY public.competitive_entries.id;


-- Name: competitive_snapshots; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.competitive_snapshots (
    id bigint NOT NULL,
    generation character varying(16) NOT NULL,
    format character varying(32) NOT NULL,
    month character varying(7) NOT NULL,
    rating character varying(16) NOT NULL,
    cutoff double precision NOT NULL,
    battles bigint NOT NULL,
    source_url text NOT NULL,
    checksum character varying(64) NOT NULL,
    fetched_at timestamp(6) without time zone NOT NULL,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone
);


-- Name: competitive_snapshots_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.competitive_snapshots_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: competitive_snapshots_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.competitive_snapshots_id_seq OWNED BY public.competitive_snapshots.id;


-- Name: competitive_usage; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.competitive_usage (
    id bigint NOT NULL,
    snapshot_id bigint NOT NULL,
    pokemon_name character varying(255) NOT NULL,
    rank integer NOT NULL,
    usage double precision NOT NULL,
    raw_count bigint NOT NULL
);


-- Name: competitive_usage_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.competitive_usage_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: competitive_usage_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.competitive_usage_id_seq OWNED BY public.competitive_usage.id;


-- Name: document_chunks; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.document_chunks (
    id bigint NOT NULL,
    document_id bigint NOT NULL,
    chunk_index integer NOT NULL,
    content text NOT NULL,
    embedding public.vector(768) NOT NULL,
    checksum character varying(64) NOT NULL,
    created_at timestamp(6) without time zone NOT NULL
);


-- Name: document_chunks_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.document_chunks_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: document_chunks_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.document_chunks_id_seq OWNED BY public.document_chunks.id;


-- Name: documents; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.documents (
    id bigint NOT NULL,
    kind character varying(32) NOT NULL,
    source_id character varying(255) NOT NULL,
    title character varying(255) NOT NULL,
    url text NOT NULL,
    language character varying(16) DEFAULT 'pt-BR'::character varying NOT NULL,
    published boolean DEFAULT false NOT NULL,
    content_hash character varying(64) NOT NULL,
    indexed_at timestamp(6) without time zone,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone
);


-- Name: documents_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.documents_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: documents_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.documents_id_seq OWNED BY public.documents.id;


-- Name: failed_jobs; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.failed_jobs (
    id bigint NOT NULL,
    job_id character varying(36) NOT NULL,
    connection character varying(255) NOT NULL,
    queue character varying(255) NOT NULL,
    payload text NOT NULL,
    error text NOT NULL,
    failed_at timestamp(6) without time zone NOT NULL
);


-- Name: failed_jobs_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.failed_jobs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: failed_jobs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.failed_jobs_id_seq OWNED BY public.failed_jobs.id;


-- Name: job_batch_jobs; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.job_batch_jobs (
    batch_id character varying(36) NOT NULL,
    job_id character varying(36) NOT NULL,
    status character varying(16) NOT NULL
);


-- Name: job_batches; Type: TABLE; Schema: public; Owner: -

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


-- Name: jobs; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.jobs (
    id bigint NOT NULL,
    queue character varying(255) NOT NULL,
    payload text NOT NULL,
    attempts integer DEFAULT 0 NOT NULL,
    reserved_at timestamp(6) without time zone,
    available_at timestamp(6) without time zone NOT NULL,
    created_at timestamp(6) without time zone NOT NULL
);


-- Name: jobs_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.jobs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: jobs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.jobs_id_seq OWNED BY public.jobs.id;


-- Name: migrations; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.migrations (
    id integer NOT NULL,
    migration character varying(255) NOT NULL,
    batch integer NOT NULL
);


-- Name: migrations_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.migrations_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: migrations_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.migrations_id_seq OWNED BY public.migrations.id;


-- Name: news_articles; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.news_articles (
    id bigint NOT NULL,
    source_id bigint NOT NULL,
    title character varying(255) NOT NULL,
    slug character varying(255) NOT NULL,
    url text NOT NULL,
    summary text,
    content text,
    image_url text,
    author character varying(255),
    published_at timestamp(6) without time zone NOT NULL,
    status character varying(16) DEFAULT 'draft'::character varying NOT NULL,
    content_hash character varying(32) NOT NULL,
    reviewed_by bigint,
    reviewed_at timestamp(6) without time zone,
    review_note text,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone
);


-- Name: news_articles_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.news_articles_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: news_articles_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.news_articles_id_seq OWNED BY public.news_articles.id;


-- Name: news_ingestion_runs; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.news_ingestion_runs (
    id bigint NOT NULL,
    source_id bigint NOT NULL,
    status character varying(16) NOT NULL,
    started_at timestamp(6) without time zone NOT NULL,
    finished_at timestamp(6) without time zone,
    items_found integer DEFAULT 0 NOT NULL,
    created_count integer DEFAULT 0 NOT NULL,
    skipped_count integer DEFAULT 0 NOT NULL,
    failed_count integer DEFAULT 0 NOT NULL,
    error text
);


-- Name: news_ingestion_runs_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.news_ingestion_runs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: news_ingestion_runs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.news_ingestion_runs_id_seq OWNED BY public.news_ingestion_runs.id;


-- Name: news_reviews; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.news_reviews (
    id bigint NOT NULL,
    article_id bigint NOT NULL,
    reviewer_id bigint NOT NULL,
    decision character varying(16) NOT NULL,
    note text,
    created_at timestamp(6) without time zone NOT NULL
);


-- Name: news_reviews_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.news_reviews_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: news_reviews_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.news_reviews_id_seq OWNED BY public.news_reviews.id;


-- Name: news_sources; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.news_sources (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    slug character varying(255) NOT NULL,
    feed_url text NOT NULL,
    site_url text,
    language character varying(16) DEFAULT 'pt-BR'::character varying NOT NULL,
    active boolean DEFAULT true NOT NULL,
    last_fetched_at timestamp(6) without time zone,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone
);


-- Name: news_sources_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.news_sources_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: news_sources_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.news_sources_id_seq OWNED BY public.news_sources.id;


-- Name: pokemon; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.pokemon (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    image character varying(255) NOT NULL,
    shiny_image character varying(255),
    height_m double precision NOT NULL,
    weight_kg double precision NOT NULL,
    base_experience integer,
    source character varying(32) NOT NULL,
    source_updated_at timestamp(6) without time zone NOT NULL,
    content_hash character varying(32) NOT NULL,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone
);


-- Name: pokemon_abilities; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.pokemon_abilities (
    id bigint NOT NULL,
    pokemon_id bigint NOT NULL,
    ability_id bigint NOT NULL,
    is_hidden boolean NOT NULL,
    slot integer NOT NULL
);


-- Name: pokemon_abilities_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.pokemon_abilities_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: pokemon_abilities_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.pokemon_abilities_id_seq OWNED BY public.pokemon_abilities.id;


-- Name: pokemon_species; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.pokemon_species (
    id bigint NOT NULL,
    pokemon_id bigint NOT NULL,
    genus character varying(255),
    flavor_text text
);


-- Name: pokemon_species_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.pokemon_species_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: pokemon_species_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.pokemon_species_id_seq OWNED BY public.pokemon_species.id;


-- Name: pokemon_stats; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.pokemon_stats (
    id bigint NOT NULL,
    pokemon_id bigint NOT NULL,
    stat_id bigint NOT NULL,
    value integer NOT NULL,
    sort_order integer NOT NULL
);


-- Name: pokemon_stats_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.pokemon_stats_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: pokemon_stats_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.pokemon_stats_id_seq OWNED BY public.pokemon_stats.id;


-- Name: pokemon_sync_runs; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.pokemon_sync_runs (
    id bigint NOT NULL,
    source character varying(32) NOT NULL,
    status character varying(16) NOT NULL,
    started_at timestamp(6) without time zone NOT NULL,
    finished_at timestamp(6) without time zone,
    created_count integer DEFAULT 0 NOT NULL,
    updated_count integer DEFAULT 0 NOT NULL,
    skipped_count integer DEFAULT 0 NOT NULL,
    failed_count integer DEFAULT 0 NOT NULL,
    error text
);


-- Name: pokemon_sync_runs_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.pokemon_sync_runs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: pokemon_sync_runs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.pokemon_sync_runs_id_seq OWNED BY public.pokemon_sync_runs.id;


-- Name: pokemon_types; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.pokemon_types (
    id bigint NOT NULL,
    pokemon_id bigint NOT NULL,
    type_id bigint NOT NULL,
    slot integer NOT NULL
);


-- Name: pokemon_types_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.pokemon_types_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: pokemon_types_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.pokemon_types_id_seq OWNED BY public.pokemon_types.id;


-- Name: sessions; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.sessions (
    id character varying(255) NOT NULL,
    user_id bigint,
    ip_address character varying(45),
    user_agent text,
    payload text NOT NULL,
    last_activity timestamp(6) without time zone NOT NULL
);


-- Name: stats; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.stats (
    id bigint NOT NULL,
    name character varying(255) NOT NULL
);


-- Name: stats_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.stats_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: stats_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.stats_id_seq OWNED BY public.stats.id;


-- Name: team_format_bans; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.team_format_bans (
    id bigint NOT NULL,
    format character varying(32) NOT NULL,
    kind character varying(16) NOT NULL,
    name character varying(255) NOT NULL
);


-- Name: team_format_bans_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.team_format_bans_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: team_format_bans_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.team_format_bans_id_seq OWNED BY public.team_format_bans.id;


-- Name: team_pokemon; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.team_pokemon (
    id bigint NOT NULL,
    team_id bigint NOT NULL,
    slot integer NOT NULL,
    species character varying(255) NOT NULL,
    ability character varying(255) NOT NULL,
    item character varying(255) NOT NULL,
    nature character varying(255) NOT NULL,
    moves jsonb NOT NULL,
    evs jsonb NOT NULL,
    ivs jsonb NOT NULL
);


-- Name: team_pokemon_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.team_pokemon_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: team_pokemon_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.team_pokemon_id_seq OWNED BY public.team_pokemon.id;


-- Name: teams; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.teams (
    id bigint NOT NULL,
    user_id bigint NOT NULL,
    name character varying(255) NOT NULL,
    format character varying(32) NOT NULL,
    public_token character varying(64) NOT NULL,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone
);


-- Name: teams_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.teams_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: teams_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.teams_id_seq OWNED BY public.teams.id;


-- Name: types; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.types (
    id bigint NOT NULL,
    name character varying(255) NOT NULL
);


-- Name: types_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.types_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: types_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.types_id_seq OWNED BY public.types.id;


-- Name: users; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.users (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    email character varying(255) NOT NULL,
    email_verified_at timestamp(6) without time zone,
    password character varying(255) NOT NULL,
    remember_token character varying(100),
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone,
    is_admin boolean DEFAULT false NOT NULL
);


-- Name: users_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.users_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: users_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.users_id_seq OWNED BY public.users.id;


-- Name: abilities id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.abilities ALTER COLUMN id SET DEFAULT nextval('public.abilities_id_seq'::regclass);


-- Name: card_prices id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.card_prices ALTER COLUMN id SET DEFAULT nextval('public.card_prices_id_seq'::regclass);


-- Name: card_sync_runs id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.card_sync_runs ALTER COLUMN id SET DEFAULT nextval('public.card_sync_runs_id_seq'::regclass);


-- Name: card_variants id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.card_variants ALTER COLUMN id SET DEFAULT nextval('public.card_variants_id_seq'::regclass);


-- Name: chat_conversations id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.chat_conversations ALTER COLUMN id SET DEFAULT nextval('public.chat_conversations_id_seq'::regclass);


-- Name: chat_messages id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.chat_messages ALTER COLUMN id SET DEFAULT nextval('public.chat_messages_id_seq'::regclass);


-- Name: competitive_entries id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.competitive_entries ALTER COLUMN id SET DEFAULT nextval('public.competitive_entries_id_seq'::regclass);


-- Name: competitive_snapshots id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.competitive_snapshots ALTER COLUMN id SET DEFAULT nextval('public.competitive_snapshots_id_seq'::regclass);


-- Name: competitive_usage id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.competitive_usage ALTER COLUMN id SET DEFAULT nextval('public.competitive_usage_id_seq'::regclass);


-- Name: document_chunks id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.document_chunks ALTER COLUMN id SET DEFAULT nextval('public.document_chunks_id_seq'::regclass);


-- Name: documents id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.documents ALTER COLUMN id SET DEFAULT nextval('public.documents_id_seq'::regclass);


-- Name: failed_jobs id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.failed_jobs ALTER COLUMN id SET DEFAULT nextval('public.failed_jobs_id_seq'::regclass);


-- Name: jobs id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.jobs ALTER COLUMN id SET DEFAULT nextval('public.jobs_id_seq'::regclass);


-- Name: migrations id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.migrations ALTER COLUMN id SET DEFAULT nextval('public.migrations_id_seq'::regclass);


-- Name: news_articles id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_articles ALTER COLUMN id SET DEFAULT nextval('public.news_articles_id_seq'::regclass);


-- Name: news_ingestion_runs id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_ingestion_runs ALTER COLUMN id SET DEFAULT nextval('public.news_ingestion_runs_id_seq'::regclass);


-- Name: news_reviews id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_reviews ALTER COLUMN id SET DEFAULT nextval('public.news_reviews_id_seq'::regclass);


-- Name: news_sources id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_sources ALTER COLUMN id SET DEFAULT nextval('public.news_sources_id_seq'::regclass);


-- Name: pokemon_abilities id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_abilities ALTER COLUMN id SET DEFAULT nextval('public.pokemon_abilities_id_seq'::regclass);


-- Name: pokemon_species id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_species ALTER COLUMN id SET DEFAULT nextval('public.pokemon_species_id_seq'::regclass);


-- Name: pokemon_stats id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_stats ALTER COLUMN id SET DEFAULT nextval('public.pokemon_stats_id_seq'::regclass);


-- Name: pokemon_sync_runs id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_sync_runs ALTER COLUMN id SET DEFAULT nextval('public.pokemon_sync_runs_id_seq'::regclass);


-- Name: pokemon_types id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_types ALTER COLUMN id SET DEFAULT nextval('public.pokemon_types_id_seq'::regclass);


-- Name: stats id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.stats ALTER COLUMN id SET DEFAULT nextval('public.stats_id_seq'::regclass);


-- Name: team_format_bans id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.team_format_bans ALTER COLUMN id SET DEFAULT nextval('public.team_format_bans_id_seq'::regclass);


-- Name: team_pokemon id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.team_pokemon ALTER COLUMN id SET DEFAULT nextval('public.team_pokemon_id_seq'::regclass);


-- Name: teams id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.teams ALTER COLUMN id SET DEFAULT nextval('public.teams_id_seq'::regclass);


-- Name: types id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.types ALTER COLUMN id SET DEFAULT nextval('public.types_id_seq'::regclass);


-- Name: users id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.users ALTER COLUMN id SET DEFAULT nextval('public.users_id_seq'::regclass);


-- Name: abilities abilities_name_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.abilities
    ADD CONSTRAINT abilities_name_unique UNIQUE (name);


-- Name: abilities abilities_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.abilities
    ADD CONSTRAINT abilities_pkey PRIMARY KEY (id);


-- Name: cache_locks cache_locks_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.cache_locks
    ADD CONSTRAINT cache_locks_pkey PRIMARY KEY (key);


-- Name: cache cache_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.cache
    ADD CONSTRAINT cache_pkey PRIMARY KEY (key);


-- Name: card_prices card_prices_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.card_prices
    ADD CONSTRAINT card_prices_pkey PRIMARY KEY (id);


-- Name: card_prices card_prices_variant_id_source_currency_observed_on_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.card_prices
    ADD CONSTRAINT card_prices_variant_id_source_currency_observed_on_unique UNIQUE (variant_id, source, currency, observed_on);


-- Name: card_sets card_sets_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.card_sets
    ADD CONSTRAINT card_sets_pkey PRIMARY KEY (id);


-- Name: card_sync_runs card_sync_runs_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.card_sync_runs
    ADD CONSTRAINT card_sync_runs_pkey PRIMARY KEY (id);


-- Name: card_variants card_variants_card_id_variant_key_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.card_variants
    ADD CONSTRAINT card_variants_card_id_variant_key_unique UNIQUE (card_id, variant_key);


-- Name: card_variants card_variants_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.card_variants
    ADD CONSTRAINT card_variants_pkey PRIMARY KEY (id);


-- Name: cards cards_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.cards
    ADD CONSTRAINT cards_pkey PRIMARY KEY (id);


-- Name: chat_conversations chat_conversations_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.chat_conversations
    ADD CONSTRAINT chat_conversations_pkey PRIMARY KEY (id);


-- Name: chat_messages chat_messages_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.chat_messages
    ADD CONSTRAINT chat_messages_pkey PRIMARY KEY (id);


-- Name: competitive_entries competitive_entries_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.competitive_entries
    ADD CONSTRAINT competitive_entries_pkey PRIMARY KEY (id);


-- Name: competitive_entries competitive_entries_usage_id_kind_name_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.competitive_entries
    ADD CONSTRAINT competitive_entries_usage_id_kind_name_unique UNIQUE (usage_id, kind, name);


-- Name: competitive_snapshots competitive_snapshots_format_month_rating_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.competitive_snapshots
    ADD CONSTRAINT competitive_snapshots_format_month_rating_unique UNIQUE (format, month, rating);


-- Name: competitive_snapshots competitive_snapshots_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.competitive_snapshots
    ADD CONSTRAINT competitive_snapshots_pkey PRIMARY KEY (id);


-- Name: competitive_usage competitive_usage_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.competitive_usage
    ADD CONSTRAINT competitive_usage_pkey PRIMARY KEY (id);


-- Name: competitive_usage competitive_usage_snapshot_id_pokemon_name_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.competitive_usage
    ADD CONSTRAINT competitive_usage_snapshot_id_pokemon_name_unique UNIQUE (snapshot_id, pokemon_name);


-- Name: document_chunks document_chunks_document_id_chunk_index_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.document_chunks
    ADD CONSTRAINT document_chunks_document_id_chunk_index_unique UNIQUE (document_id, chunk_index);


-- Name: document_chunks document_chunks_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.document_chunks
    ADD CONSTRAINT document_chunks_pkey PRIMARY KEY (id);


-- Name: documents documents_kind_source_id_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.documents
    ADD CONSTRAINT documents_kind_source_id_unique UNIQUE (kind, source_id);


-- Name: documents documents_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.documents
    ADD CONSTRAINT documents_pkey PRIMARY KEY (id);


-- Name: failed_jobs failed_jobs_job_id_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.failed_jobs
    ADD CONSTRAINT failed_jobs_job_id_unique UNIQUE (job_id);


-- Name: failed_jobs failed_jobs_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.failed_jobs
    ADD CONSTRAINT failed_jobs_pkey PRIMARY KEY (id);


-- Name: job_batch_jobs job_batch_jobs_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.job_batch_jobs
    ADD CONSTRAINT job_batch_jobs_pkey PRIMARY KEY (batch_id, job_id);


-- Name: job_batches job_batches_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.job_batches
    ADD CONSTRAINT job_batches_pkey PRIMARY KEY (id);


-- Name: jobs jobs_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.jobs
    ADD CONSTRAINT jobs_pkey PRIMARY KEY (id);


-- Name: migrations migrations_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.migrations
    ADD CONSTRAINT migrations_pkey PRIMARY KEY (id);


-- Name: news_articles news_articles_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_articles
    ADD CONSTRAINT news_articles_pkey PRIMARY KEY (id);


-- Name: news_articles news_articles_slug_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_articles
    ADD CONSTRAINT news_articles_slug_unique UNIQUE (slug);


-- Name: news_articles news_articles_url_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_articles
    ADD CONSTRAINT news_articles_url_unique UNIQUE (url);


-- Name: news_ingestion_runs news_ingestion_runs_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_ingestion_runs
    ADD CONSTRAINT news_ingestion_runs_pkey PRIMARY KEY (id);


-- Name: news_reviews news_reviews_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_reviews
    ADD CONSTRAINT news_reviews_pkey PRIMARY KEY (id);


-- Name: news_sources news_sources_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_sources
    ADD CONSTRAINT news_sources_pkey PRIMARY KEY (id);


-- Name: news_sources news_sources_slug_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_sources
    ADD CONSTRAINT news_sources_slug_unique UNIQUE (slug);


-- Name: pokemon_abilities pokemon_abilities_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_abilities
    ADD CONSTRAINT pokemon_abilities_pkey PRIMARY KEY (id);


-- Name: pokemon_abilities pokemon_abilities_pokemon_id_ability_id_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_abilities
    ADD CONSTRAINT pokemon_abilities_pokemon_id_ability_id_unique UNIQUE (pokemon_id, ability_id);


-- Name: pokemon pokemon_name_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon
    ADD CONSTRAINT pokemon_name_unique UNIQUE (name);


-- Name: pokemon pokemon_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon
    ADD CONSTRAINT pokemon_pkey PRIMARY KEY (id);


-- Name: pokemon_species pokemon_species_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_species
    ADD CONSTRAINT pokemon_species_pkey PRIMARY KEY (id);


-- Name: pokemon_species pokemon_species_pokemon_id_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_species
    ADD CONSTRAINT pokemon_species_pokemon_id_unique UNIQUE (pokemon_id);


-- Name: pokemon_stats pokemon_stats_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_stats
    ADD CONSTRAINT pokemon_stats_pkey PRIMARY KEY (id);


-- Name: pokemon_stats pokemon_stats_pokemon_id_stat_id_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_stats
    ADD CONSTRAINT pokemon_stats_pokemon_id_stat_id_unique UNIQUE (pokemon_id, stat_id);


-- Name: pokemon_sync_runs pokemon_sync_runs_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_sync_runs
    ADD CONSTRAINT pokemon_sync_runs_pkey PRIMARY KEY (id);


-- Name: pokemon_types pokemon_types_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_types
    ADD CONSTRAINT pokemon_types_pkey PRIMARY KEY (id);


-- Name: pokemon_types pokemon_types_pokemon_id_type_id_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_types
    ADD CONSTRAINT pokemon_types_pokemon_id_type_id_unique UNIQUE (pokemon_id, type_id);


-- Name: sessions sessions_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.sessions
    ADD CONSTRAINT sessions_pkey PRIMARY KEY (id);


-- Name: stats stats_name_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.stats
    ADD CONSTRAINT stats_name_unique UNIQUE (name);


-- Name: stats stats_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.stats
    ADD CONSTRAINT stats_pkey PRIMARY KEY (id);


-- Name: team_format_bans team_format_bans_format_kind_name_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.team_format_bans
    ADD CONSTRAINT team_format_bans_format_kind_name_unique UNIQUE (format, kind, name);


-- Name: team_format_bans team_format_bans_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.team_format_bans
    ADD CONSTRAINT team_format_bans_pkey PRIMARY KEY (id);


-- Name: team_pokemon team_pokemon_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.team_pokemon
    ADD CONSTRAINT team_pokemon_pkey PRIMARY KEY (id);


-- Name: team_pokemon team_pokemon_team_id_slot_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.team_pokemon
    ADD CONSTRAINT team_pokemon_team_id_slot_unique UNIQUE (team_id, slot);


-- Name: teams teams_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.teams
    ADD CONSTRAINT teams_pkey PRIMARY KEY (id);


-- Name: teams teams_public_token_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.teams
    ADD CONSTRAINT teams_public_token_unique UNIQUE (public_token);


-- Name: types types_name_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.types
    ADD CONSTRAINT types_name_unique UNIQUE (name);


-- Name: types types_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.types
    ADD CONSTRAINT types_pkey PRIMARY KEY (id);


-- Name: users users_email_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.users
    ADD CONSTRAINT users_email_unique UNIQUE (email);


-- Name: users users_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.users
    ADD CONSTRAINT users_pkey PRIMARY KEY (id);


-- Name: cache_expiration_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX cache_expiration_index ON public.cache USING btree (expiration);


-- Name: cache_locks_expiration_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX cache_locks_expiration_index ON public.cache_locks USING btree (expiration);


-- Name: card_prices_card_id_currency_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX card_prices_card_id_currency_index ON public.card_prices USING btree (card_id, currency);


-- Name: card_sets_domain_release_date_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX card_sets_domain_release_date_index ON public.card_sets USING btree (domain, release_date);


-- Name: cards_domain_name_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX cards_domain_name_index ON public.cards USING btree (domain, name);


-- Name: cards_name_trgm; Type: INDEX; Schema: public; Owner: -

CREATE INDEX cards_name_trgm ON public.cards USING gin (name public.gin_trgm_ops);


-- Name: cards_set_id_number_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX cards_set_id_number_index ON public.cards USING btree (set_id, number);


-- Name: chat_conversations_user_id_updated_at_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX chat_conversations_user_id_updated_at_index ON public.chat_conversations USING btree (user_id, updated_at);


-- Name: chat_messages_conversation_id_created_at_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX chat_messages_conversation_id_created_at_index ON public.chat_messages USING btree (conversation_id, created_at);


-- Name: competitive_entries_usage_id_kind_sort_order_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX competitive_entries_usage_id_kind_sort_order_index ON public.competitive_entries USING btree (usage_id, kind, sort_order);


-- Name: competitive_snapshots_generation_format_month_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX competitive_snapshots_generation_format_month_index ON public.competitive_snapshots USING btree (generation, format, month);


-- Name: competitive_usage_name_trgm; Type: INDEX; Schema: public; Owner: -

CREATE INDEX competitive_usage_name_trgm ON public.competitive_usage USING gin (pokemon_name public.gin_trgm_ops);


-- Name: competitive_usage_snapshot_id_rank_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX competitive_usage_snapshot_id_rank_index ON public.competitive_usage USING btree (snapshot_id, rank);


-- Name: document_chunks_embedding_vectorindex; Type: INDEX; Schema: public; Owner: -

CREATE INDEX document_chunks_embedding_vectorindex ON public.document_chunks USING hnsw (embedding public.vector_cosine_ops);


-- Name: documents_published_kind_language_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX documents_published_kind_language_index ON public.documents USING btree (published, kind, language);


-- Name: failed_jobs_connection_queue_failed_at_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX failed_jobs_connection_queue_failed_at_index ON public.failed_jobs USING btree (connection, queue, failed_at);


-- Name: jobs_queue_id_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX jobs_queue_id_index ON public.jobs USING btree (queue, id);


-- Name: news_articles_source_id_published_at_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX news_articles_source_id_published_at_index ON public.news_articles USING btree (source_id, published_at);


-- Name: news_articles_status_published_at_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX news_articles_status_published_at_index ON public.news_articles USING btree (status, published_at);


-- Name: news_articles_summary_trgm; Type: INDEX; Schema: public; Owner: -

CREATE INDEX news_articles_summary_trgm ON public.news_articles USING gin (summary public.gin_trgm_ops);


-- Name: news_articles_title_trgm; Type: INDEX; Schema: public; Owner: -

CREATE INDEX news_articles_title_trgm ON public.news_articles USING gin (title public.gin_trgm_ops);


-- Name: pokemon_name_trgm; Type: INDEX; Schema: public; Owner: -

CREATE INDEX pokemon_name_trgm ON public.pokemon USING gin (name public.gin_trgm_ops);


-- Name: sessions_last_activity_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX sessions_last_activity_index ON public.sessions USING btree (last_activity);


-- Name: sessions_user_id_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX sessions_user_id_index ON public.sessions USING btree (user_id);


-- Name: teams_user_id_updated_at_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX teams_user_id_updated_at_index ON public.teams USING btree (user_id, updated_at);


-- Name: card_prices card_prices_card_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.card_prices
    ADD CONSTRAINT card_prices_card_id_foreign FOREIGN KEY (card_id) REFERENCES public.cards(id) ON DELETE CASCADE;


-- Name: card_prices card_prices_variant_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.card_prices
    ADD CONSTRAINT card_prices_variant_id_foreign FOREIGN KEY (variant_id) REFERENCES public.card_variants(id) ON DELETE CASCADE;


-- Name: card_variants card_variants_card_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.card_variants
    ADD CONSTRAINT card_variants_card_id_foreign FOREIGN KEY (card_id) REFERENCES public.cards(id) ON DELETE CASCADE;


-- Name: cards cards_set_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.cards
    ADD CONSTRAINT cards_set_id_foreign FOREIGN KEY (set_id) REFERENCES public.card_sets(id) ON DELETE CASCADE;


-- Name: chat_conversations chat_conversations_user_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.chat_conversations
    ADD CONSTRAINT chat_conversations_user_id_foreign FOREIGN KEY (user_id) REFERENCES public.users(id) ON DELETE CASCADE;


-- Name: chat_messages chat_messages_conversation_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.chat_messages
    ADD CONSTRAINT chat_messages_conversation_id_foreign FOREIGN KEY (conversation_id) REFERENCES public.chat_conversations(id) ON DELETE CASCADE;


-- Name: competitive_entries competitive_entries_usage_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.competitive_entries
    ADD CONSTRAINT competitive_entries_usage_id_foreign FOREIGN KEY (usage_id) REFERENCES public.competitive_usage(id) ON DELETE CASCADE;


-- Name: competitive_usage competitive_usage_snapshot_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.competitive_usage
    ADD CONSTRAINT competitive_usage_snapshot_id_foreign FOREIGN KEY (snapshot_id) REFERENCES public.competitive_snapshots(id) ON DELETE CASCADE;


-- Name: document_chunks document_chunks_document_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.document_chunks
    ADD CONSTRAINT document_chunks_document_id_foreign FOREIGN KEY (document_id) REFERENCES public.documents(id) ON DELETE CASCADE;


-- Name: news_articles news_articles_reviewed_by_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_articles
    ADD CONSTRAINT news_articles_reviewed_by_foreign FOREIGN KEY (reviewed_by) REFERENCES public.users(id) ON DELETE SET NULL;


-- Name: news_articles news_articles_source_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_articles
    ADD CONSTRAINT news_articles_source_id_foreign FOREIGN KEY (source_id) REFERENCES public.news_sources(id) ON DELETE CASCADE;


-- Name: news_ingestion_runs news_ingestion_runs_source_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_ingestion_runs
    ADD CONSTRAINT news_ingestion_runs_source_id_foreign FOREIGN KEY (source_id) REFERENCES public.news_sources(id) ON DELETE CASCADE;


-- Name: news_reviews news_reviews_article_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_reviews
    ADD CONSTRAINT news_reviews_article_id_foreign FOREIGN KEY (article_id) REFERENCES public.news_articles(id) ON DELETE CASCADE;


-- Name: news_reviews news_reviews_reviewer_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.news_reviews
    ADD CONSTRAINT news_reviews_reviewer_id_foreign FOREIGN KEY (reviewer_id) REFERENCES public.users(id) ON DELETE CASCADE;


-- Name: pokemon_abilities pokemon_abilities_ability_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_abilities
    ADD CONSTRAINT pokemon_abilities_ability_id_foreign FOREIGN KEY (ability_id) REFERENCES public.abilities(id) ON DELETE CASCADE;


-- Name: pokemon_abilities pokemon_abilities_pokemon_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_abilities
    ADD CONSTRAINT pokemon_abilities_pokemon_id_foreign FOREIGN KEY (pokemon_id) REFERENCES public.pokemon(id) ON DELETE CASCADE;


-- Name: pokemon_species pokemon_species_pokemon_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_species
    ADD CONSTRAINT pokemon_species_pokemon_id_foreign FOREIGN KEY (pokemon_id) REFERENCES public.pokemon(id) ON DELETE CASCADE;


-- Name: pokemon_stats pokemon_stats_pokemon_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_stats
    ADD CONSTRAINT pokemon_stats_pokemon_id_foreign FOREIGN KEY (pokemon_id) REFERENCES public.pokemon(id) ON DELETE CASCADE;


-- Name: pokemon_stats pokemon_stats_stat_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_stats
    ADD CONSTRAINT pokemon_stats_stat_id_foreign FOREIGN KEY (stat_id) REFERENCES public.stats(id) ON DELETE CASCADE;


-- Name: pokemon_types pokemon_types_pokemon_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_types
    ADD CONSTRAINT pokemon_types_pokemon_id_foreign FOREIGN KEY (pokemon_id) REFERENCES public.pokemon(id) ON DELETE CASCADE;


-- Name: pokemon_types pokemon_types_type_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.pokemon_types
    ADD CONSTRAINT pokemon_types_type_id_foreign FOREIGN KEY (type_id) REFERENCES public.types(id) ON DELETE CASCADE;


-- Name: team_pokemon team_pokemon_team_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.team_pokemon
    ADD CONSTRAINT team_pokemon_team_id_foreign FOREIGN KEY (team_id) REFERENCES public.teams(id) ON DELETE CASCADE;


-- Name: teams teams_user_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.teams
    ADD CONSTRAINT teams_user_id_foreign FOREIGN KEY (user_id) REFERENCES public.users(id) ON DELETE CASCADE;


-- Name: grading_reports; Type: TABLE; Schema: public; Owner: -

CREATE TABLE public.grading_reports (
    id bigint NOT NULL,
    user_id bigint NOT NULL,
    kind character varying(16) NOT NULL,
    certificate_code character varying(32) NOT NULL,
    grade integer NOT NULL,
    summary text NOT NULL,
    payload jsonb NOT NULL,
    integrity_hash character varying(64) NOT NULL,
    created_at timestamp(6) without time zone NOT NULL
);


-- Name: grading_reports_id_seq; Type: SEQUENCE; Schema: public; Owner: -

CREATE SEQUENCE public.grading_reports_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


-- Name: grading_reports_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -

ALTER SEQUENCE public.grading_reports_id_seq OWNED BY public.grading_reports.id;


-- Name: grading_reports id; Type: DEFAULT; Schema: public; Owner: -

ALTER TABLE ONLY public.grading_reports ALTER COLUMN id SET DEFAULT nextval('public.grading_reports_id_seq'::regclass);


-- Name: grading_reports grading_reports_pkey; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.grading_reports
    ADD CONSTRAINT grading_reports_pkey PRIMARY KEY (id);


-- Name: grading_reports grading_reports_certificate_code_unique; Type: CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.grading_reports
    ADD CONSTRAINT grading_reports_certificate_code_unique UNIQUE (certificate_code);


-- Name: grading_reports grading_reports_user_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -

ALTER TABLE ONLY public.grading_reports
    ADD CONSTRAINT grading_reports_user_id_foreign FOREIGN KEY (user_id) REFERENCES public.users(id) ON DELETE CASCADE;


-- Name: grading_reports_user_id_created_at_index; Type: INDEX; Schema: public; Owner: -

CREATE INDEX grading_reports_user_id_created_at_index ON public.grading_reports USING btree (user_id, created_at);


-- PostgreSQL database dump complete
