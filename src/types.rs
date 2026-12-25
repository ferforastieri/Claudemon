use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokemonSummary {
    pub id: u32,
    pub name: String,
    pub image: String,
    pub types: Vec<String>,
    #[serde(default)]
    pub card: Option<Card>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokemonListing {
    pub items: Vec<PokemonSummary>,
    pub page: u32,
    pub per_page: u32,
    pub total: u32,
    pub total_pages: u32,
    pub has_previous: bool,
    pub has_next: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokemonAbility {
    pub name: String,
    pub is_hidden: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokemonStat {
    pub name: String,
    pub value: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokemonMove {
    pub name: String,
    pub level: Option<u32>,
    pub method: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokemonDetail {
    pub id: u32,
    pub name: String,
    pub image: String,
    pub shiny_image: Option<String>,
    pub types: Vec<String>,
    pub abilities: Vec<PokemonAbility>,
    pub stats: Vec<PokemonStat>,
    #[serde(default)]
    pub moves: Vec<PokemonMove>,
    pub height_m: f64,
    pub weight_kg: f64,
    pub base_experience: Option<u32>,
    pub genus: Option<String>,
    pub flavor_text: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub id: String,
    pub name: String,
    pub image: Option<String>,
    pub set_name: String,
    pub set_id: String,
    pub rarity: Option<String>,
    pub category: Option<String>,
    pub hp: Option<u32>,
    pub types: Vec<String>,
    pub price_usd: Option<f64>,
    pub price_eur: Option<f64>,
    pub price_updated: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardPricePoint {
    pub observed_on: String,
    pub amount: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardVariantPrice {
    pub source: String,
    pub currency: String,
    pub amount: f64,
    pub observed_on: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardVariantDetail {
    pub key: String,
    pub kind: Option<String>,
    pub subtype: Option<String>,
    pub size: Option<String>,
    pub stamp: Option<String>,
    pub prices: Vec<CardVariantPrice>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardDetail {
    pub id: String,
    pub name: String,
    pub image: Option<String>,
    pub set_name: String,
    pub set_id: String,
    pub set_release_date: Option<String>,
    pub local_id: Option<String>,
    pub rarity: Option<String>,
    pub category: Option<String>,
    pub hp: Option<u32>,
    pub types: Vec<String>,
    pub price_usd: Option<f64>,
    pub price_eur: Option<f64>,
    pub price_updated: Option<String>,
    pub variants: Vec<CardVariantDetail>,
    pub usd_history: Vec<CardPricePoint>,
    pub eur_history: Vec<CardPricePoint>,
    pub related: Vec<Card>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardListing {
    pub items: Vec<Card>,
    pub page: u32,
    pub per_page: u32,
    pub total: Option<u32>,
    pub total_pages: Option<u32>,
    pub has_previous: bool,
    pub has_next: bool,
    pub set_name: Option<String>,
    pub set_release_date: Option<String>,
    pub query: Option<String>,
    pub domain: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardSetSummary {
    pub id: String,
    pub domain: String,
    pub name: String,
    pub release_date: Option<String>,
    pub logo: Option<String>,
    pub card_count: i64,
    pub total: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardSetsData {
    pub sets: Vec<CardSetSummary>,
    pub domain: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchItem {
    pub title: String,
    pub subtitle: String,
    pub url: String,
    pub image: Option<String>,
    #[serde(default)]
    pub pokemon_id: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GlobalResults {
    pub pokemon: Vec<SearchItem>,
    pub cards: Vec<SearchItem>,
    pub news: Vec<SearchItem>,
    pub competitive: Vec<SearchItem>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArticleSummary {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub summary: Option<String>,
    pub image_url: Option<String>,
    pub source_name: String,
    pub source_slug: String,
    pub published_at: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsListing {
    pub items: Vec<ArticleSummary>,
    pub page: u32,
    pub per_page: u32,
    pub total: u32,
    pub total_pages: u32,
    pub has_previous: bool,
    pub has_next: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NewsSource {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub feed_url: String,
    pub site_url: Option<String>,
    pub language: Option<String>,
    pub active: bool,
    pub last_fetched_at: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArticleDetail {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub url: String,
    pub summary: Option<String>,
    pub content: Option<String>,
    pub image_url: Option<String>,
    pub author: Option<String>,
    pub source_name: String,
    pub source_slug: String,
    pub source_url: String,
    pub published_at: String,
    pub related: Vec<ArticleSummary>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompetitivePeriod {
    pub id: i64,
    pub generation: String,
    pub format: String,
    pub month: String,
    pub rating: String,
    pub cutoff: f64,
    pub battles: i64,
    pub source_url: String,
    pub fetched_at: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompetitiveUsageRow {
    pub id: i64,
    pub rank: i32,
    pub name: String,
    pub usage: f64,
    pub raw_count: i64,
    pub delta: Option<f64>,
    #[serde(default)]
    pub pokemon_id: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompetitiveIndexData {
    pub periods: Vec<CompetitivePeriod>,
    pub selected: Option<CompetitivePeriod>,
    pub usage: Vec<CompetitiveUsageRow>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompetitiveEntry {
    pub name: String,
    pub percent: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompetitiveGroup {
    pub kind: String,
    pub entries: Vec<CompetitiveEntry>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompetitiveDetail {
    pub id: i64,
    pub rank: i32,
    pub name: String,
    #[serde(default)]
    pub pokemon_id: Option<i64>,
    pub usage: f64,
    pub raw_count: i64,
    pub delta: Option<f64>,
    pub snapshot: CompetitivePeriod,
    pub groups: Vec<CompetitiveGroup>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Spread {
    pub hp: i32,
    pub atk: i32,
    pub def: i32,
    pub spa: i32,
    pub spd: i32,
    pub spe: i32,
}

impl Spread {
    pub fn zero() -> Self {
        Self::default()
    }

    pub fn max_ivs() -> Self {
        Self {
            hp: 31,
            atk: 31,
            def: 31,
            spa: 31,
            spd: 31,
            spe: 31,
        }
    }

    pub fn get(&self, stat: &str) -> i32 {
        match stat {
            "hp" => self.hp,
            "atk" => self.atk,
            "def" => self.def,
            "spa" => self.spa,
            "spd" => self.spd,
            "spe" => self.spe,
            _ => 0,
        }
    }

    pub fn set(&mut self, stat: &str, value: i32) {
        match stat {
            "hp" => self.hp = value,
            "atk" => self.atk = value,
            "def" => self.def = value,
            "spa" => self.spa = value,
            "spd" => self.spd = value,
            "spe" => self.spe = value,
            _ => {}
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamSummary {
    pub id: i64,
    pub name: String,
    pub format: String,
    pub public_token: String,
    pub updated_at: String,
    pub slot_count: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamSlot {
    pub slot: i32,
    pub species: String,
    #[serde(default)]
    pub pokemon_id: Option<i64>,
    pub ability: String,
    pub item: String,
    pub nature: String,
    pub moves: Vec<String>,
    pub evs: Spread,
    pub ivs: Spread,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamView {
    pub id: i64,
    pub name: String,
    pub format: String,
    pub public_token: String,
    pub slots: Vec<TeamSlot>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicTeam {
    pub name: String,
    pub format: String,
    pub slots: Vec<TeamSlot>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokemonOption {
    pub id: i64,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamOptions {
    pub formats: Vec<String>,
    pub pokemon: Vec<PokemonOption>,
    pub moves: Vec<String>,
    pub items: Vec<String>,
    pub abilities: Vec<String>,
    pub natures: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotAnalysis {
    pub slot: i32,
    pub species: String,
    #[serde(default)]
    pub pokemon_id: Option<i64>,
    pub types: Vec<String>,
    pub weaknesses: Vec<String>,
    pub resistances: Vec<String>,
    pub immunities: Vec<String>,
    pub speed: i32,
    pub offensive_coverage: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeedTier {
    pub species: String,
    #[serde(default)]
    pub pokemon_id: Option<i64>,
    pub speed: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamAnalysis {
    pub slots: Vec<SlotAnalysis>,
    pub speed_tiers: Vec<SpeedTier>,
    pub coverage: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DamageResult {
    pub attacker: String,
    pub defender: String,
    pub move_name: String,
    pub move_type: String,
    pub category: String,
    pub power: u32,
    pub effectiveness: f64,
    pub stab: f64,
    pub critical: bool,
    pub damage_min: i32,
    pub damage_max: i32,
    pub defender_hp: i32,
    pub percent_min: f64,
    pub percent_max: f64,
    pub ko: bool,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    #[serde(default)]
    pub email_verified_at: Option<String>,
    #[serde(default)]
    pub is_admin: bool,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Citation {
    pub source: String,
    pub url: Option<String>,
    #[serde(default)]
    pub retrieved_at: Option<String>,
    pub label: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessageView {
    pub role: String,
    pub content: String,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub total_tokens: Option<i32>,
    #[serde(default)]
    pub citations: Option<Vec<Citation>>,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatView {
    pub conversation_id: i64,
    pub messages: Vec<ChatMessageView>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatConversationSummary {
    pub id: i64,
    pub title: String,
    #[serde(default)]
    pub updated_at: Option<String>,
    pub message_count: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartnerGroup {
    pub usage_id: i64,
    pub name: String,
    pub format: String,
    pub members: Vec<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeData {
    #[serde(default)]
    pub chat: Option<ChatView>,
    pub authenticated: bool,
    #[serde(default)]
    pub trending_cards: Vec<Card>,
    #[serde(default)]
    pub trending_teams: Vec<PartnerGroup>,
    #[serde(default)]
    pub latest_news: Option<ArticleSummary>,
    #[serde(default)]
    pub conversations: Vec<ChatConversationSummary>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionData {
    pub user: Option<User>,
    #[serde(default)]
    pub authenticated: bool,
    #[serde(default)]
    pub csrf_token: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokedexIndexData {
    pub listing: PokemonListing,
    pub q: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PokemonShowData {
    pub pokemon: PokemonDetail,
    #[serde(default)]
    pub related_cards: Vec<Card>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardsIndexData {
    pub listing: CardListing,
    pub q: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CardShowData {
    pub card: CardDetail,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchIndexData {
    pub query: String,
    pub results: GlobalResults,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NewsFilters {
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub to: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NewsIndexData {
    pub listing: NewsListing,
    pub sources: Vec<NewsSource>,
    pub filters: NewsFilters,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NewsShowData {
    pub article: ArticleDetail,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CompetitiveFilters {
    #[serde(default)]
    pub generation: String,
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub month: String,
    #[serde(default)]
    pub rating: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CompetitiveIndexResponse {
    pub data: CompetitiveIndexData,
    pub filters: CompetitiveFilters,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CompetitiveShowData {
    pub data: CompetitiveDetail,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TeamsIndexData {
    pub teams: Vec<TeamSummary>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TeamFormData {
    pub options: TeamOptions,
    #[serde(default)]
    pub team: Option<TeamView>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TeamShowData {
    pub team: TeamView,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TeamAnalysisData {
    pub team: TeamView,
    pub analysis: TeamAnalysis,
    pub pokemon: Vec<PokemonOption>,
    #[serde(default)]
    pub result: Option<DamageResult>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PublicTeamData {
    pub team: PublicTeam,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ProfileData {
    pub user: User,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MutationResponse {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub redirect: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatResponse {
    #[serde(default)]
    pub chat: Option<ChatView>,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GuestChatResponse {
    pub reply: ChatMessageView,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminArticle {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub url: String,
    pub status: String,
    pub source_name: String,
    pub published_at: String,
    pub summary: Option<String>,
    pub review_note: Option<String>,
    pub reviewed_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NewsIngestionRun {
    pub id: i64,
    pub source_id: i64,
    pub status: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub items_found: i32,
    pub created_count: i32,
    pub skipped_count: i32,
    pub failed_count: i32,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AdminNewsIndexData {
    pub sources: Vec<NewsSource>,
    pub drafts: Vec<AdminArticle>,
    pub recent: Vec<AdminArticle>,
    pub runs: Vec<NewsIngestionRun>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AdminNewsArticle {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub url: String,
    pub summary: Option<String>,
    pub content: Option<String>,
    pub image_url: Option<String>,
    pub author: Option<String>,
    pub published_at: String,
    pub status: String,
    pub review_note: Option<String>,
    pub reviewed_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminReviewEntry {
    pub decision: String,
    pub note: Option<String>,
    pub reviewer_name: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AdminNewsShowData {
    pub article: AdminNewsArticle,
    pub source: NewsSource,
    pub reviews: Vec<AdminReviewEntry>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ErrorPayload {
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub errors: BTreeMap<String, Vec<String>>,
}

pub type JsonMap = BTreeMap<String, Value>;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardIdentification {
    #[serde(default)]
    pub identified: bool,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub set_name: String,
    #[serde(default)]
    pub set_code: String,
    #[serde(default)]
    pub number: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub rarity: String,
    #[serde(default)]
    pub confidence: String,
    #[serde(default)]
    pub notes: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardSubscores {
    pub centering: u8,
    pub corners: u8,
    pub edges: u8,
    pub surface: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradingBlackAndWhite {
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub edges: String,
    #[serde(default)]
    pub corners: String,
    #[serde(default)]
    pub surface: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradingFlaw {
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub severity: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardGradingData {
    pub identification: CardIdentification,
    pub subscores: CardSubscores,
    pub black_and_white: GradingBlackAndWhite,
    #[serde(default)]
    pub flaws: Vec<GradingFlaw>,
    #[serde(default)]
    pub confidence: String,
    #[serde(default)]
    pub limitations: Vec<String>,
    #[serde(default)]
    pub extra_count: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradingFactor {
    #[serde(default)]
    pub factor: String,
    #[serde(default)]
    pub impact: String,
    #[serde(default)]
    pub explanation: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameGradingData {
    pub pokemon: String,
    pub game: String,
    #[serde(default)]
    pub origin: String,
    #[serde(default)]
    pub year: Option<u16>,
    #[serde(default)]
    pub shiny: bool,
    #[serde(default)]
    pub event: String,
    #[serde(default)]
    pub ribbon: String,
    #[serde(default)]
    pub ball: String,
    #[serde(default)]
    pub level: Option<u16>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub has_photo: bool,
    #[serde(default)]
    pub tier: String,
    #[serde(default)]
    pub rarity_factors: Vec<GradingFactor>,
    #[serde(default)]
    pub confidence: String,
    #[serde(default)]
    pub limitations: Vec<String>,
    #[serde(default)]
    pub legitimacy_note: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradingReportSummary {
    pub id: i64,
    pub kind: String,
    pub title: String,
    pub grade: u8,
    pub grade_label: String,
    pub summary: String,
    pub certificate_code: String,
    pub certificate_url: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradingReportView {
    pub id: i64,
    pub kind: String,
    pub title: String,
    pub grade: u8,
    pub grade_label: String,
    pub summary: String,
    pub certificate_code: String,
    pub certificate_url: String,
    pub integrity_hash: String,
    pub created_at: String,
    #[serde(default)]
    pub card: Option<CardGradingData>,
    #[serde(default)]
    pub game: Option<GameGradingData>,
    pub disclaimer: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradingHistoryData {
    #[serde(default)]
    pub reports: Vec<GradingReportSummary>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradingReportResponse {
    pub report: GradingReportView,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradingCertificateResponse {
    pub report: GradingReportView,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradingScan {
    pub kind: String,
    #[serde(default)]
    pub card: Option<CardIdentification>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradingIdentifyResponse {
    pub scan: GradingScan,
}
