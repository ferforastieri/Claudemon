use laravel::db::{self, Json};
use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize, db::Json)]
pub struct StatSpread {
    pub hp: i32,
    pub atk: i32,
    pub def: i32,
    pub spa: i32,
    pub spd: i32,
    pub spe: i32,
}

impl StatSpread {
    pub fn total(&self) -> i32 {
        self.hp + self.atk + self.def + self.spa + self.spd + self.spe
    }
}

#[model]
pub struct Team {
    pub id: i64,
    pub user_id: u64,
    pub name: String,
    pub format: String,
    pub public_token: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct TeamPokemon {
    pub id: i64,
    pub team_id: i64,
    pub slot: i32,
    pub species: String,
    pub ability: String,
    pub item: String,
    pub nature: String,
    pub moves: Json<Vec<String>>,
    pub evs: StatSpread,
    pub ivs: StatSpread,
}

#[model]
pub struct TeamFormatBan {
    pub id: i64,
    pub format: String,
    pub kind: String,
    pub name: String,
}

pub struct TeamPolicy;

#[laravel::auth::policy]
impl TeamPolicy {
    pub fn view(user: &crate::models::User, team: &Team) -> bool {
        user.id == team.user_id
    }

    pub fn update(user: &crate::models::User, team: &Team) -> bool {
        user.id == team.user_id
    }

    pub fn delete(user: &crate::models::User, team: &Team) -> bool {
        user.id == team.user_id
    }
}

pub fn new_public_token() -> String {
    Uuid::new_v4().to_string()
}
