// Generated from the API reference. Do not edit.
//! Response types.

use std::collections::HashMap;
use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PlayerName {
    /// A unique ID that never changes.
    pub id: String,
    /// The name to show. It isn't unique, and can change at any time.
    pub nickname: String,
    /// The account's username. It's unique, but it can change.
    pub username: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Player {
    /// A unique ID that never changes.
    pub id: String,
    /// The name to show. It isn't unique, and can change at any time.
    pub nickname: String,
    /// The account's username. It's unique, but it can change.
    pub username: String,
    /// Account level.
    pub level: u64,
    /// The date they created their account.
    pub member_since: String,
    /// The equipped banner, or `None`.
    pub banner: Option<String>,
    /// The equipped title, or the title of a post.
    pub title: Option<String>,
    /// The leaderboards they're currently in the top 100 of.
    pub places: Vec<Place>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Place {
    /// The leaderboard's ID.
    pub board: Board,
    /// `week` or `all`.
    pub period: Period,
    /// Their position in the match or on the leaderboard.
    pub place: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PlayerStats {
    /// A unique ID that never changes.
    pub id: String,
    /// Account level.
    pub level: u64,
    /// Matches played, or a list of matches.
    pub matches: u64,
    /// Matches won.
    pub wins: u64,
    /// Matches lost.
    pub losses: u64,
    /// Matches drawn.
    pub draws: u64,
    /// The share of matches won, from 0 to 1.
    pub win_rate: f64,
    pub kills: u64,
    pub deaths: u64,
    pub assists: u64,
    /// Kills divided by deaths.
    pub kd: f64,
    /// The share of shots that hit, from 0 to 1.
    pub accuracy: f64,
    /// The share of hits that were headshots, from 0 to 1.
    pub headshot_rate: f64,
    /// The most kills in a row without dying.
    pub best_streak: u64,
    /// Hours spent in matches.
    pub hours_played: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PlayerWeapon {
    /// A unique ID that never changes.
    pub id: String,
    pub kills: u64,
    /// Shots fired.
    pub shots: u64,
    /// Shots that hit.
    pub hits: u64,
    /// The share of shots that hit, from 0 to 1.
    pub accuracy: f64,
    /// Hits that were headshots.
    pub headshots: u64,
    /// The share of hits that were headshots, from 0 to 1.
    pub headshot_rate: f64,
    /// Damage dealt. For a weapon, the damage of a single shot.
    pub damage: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Career {
    /// A unique ID that never changes.
    pub id: String,
    /// Their best results in a single match. Each one is `None` until they have one.
    pub bests: Bests,
    /// One entry for each mode, or the IDs of the modes available.
    pub modes: Vec<ModeRecord>,
    /// One entry for each map.
    pub maps: Vec<MapRecord>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Bests {
    pub kills: Option<u64>,
    /// The most kills in a row without dying.
    pub streak: Option<u64>,
    /// Damage dealt. For a weapon, the damage of a single shot.
    pub damage: Option<f64>,
    /// Kills divided by deaths.
    pub kd: Option<f64>,
    /// The share of shots that hit, from 0 to 1.
    pub accuracy: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ModeRecord {
    /// The mode's ID.
    pub mode: String,
    /// Matches played, or a list of matches.
    pub matches: u64,
    /// Matches won.
    pub wins: u64,
    /// Kills divided by deaths.
    pub kd: f64,
    /// The share of shots that hit, from 0 to 1.
    pub accuracy: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MapRecord {
    /// The map's ID.
    pub map: String,
    /// Matches played, or a list of matches.
    pub matches: u64,
    /// Matches won.
    pub wins: u64,
    /// Kills divided by deaths.
    pub kd: f64,
    /// The share of shots that hit, from 0 to 1.
    pub accuracy: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Form {
    /// A unique ID that never changes.
    pub id: String,
    /// Their stats for the current week.
    pub week: WeekStats,
    /// Their latest results, newest first.
    pub recent: Vec<MatchResult>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct WeekStats {
    /// Matches played, or a list of matches.
    pub matches: u64,
    /// Matches won.
    pub wins: u64,
    pub kills: u64,
    pub deaths: u64,
    /// The share of hits that were headshots, from 0 to 1.
    pub headshot_rate: f64,
    /// The length in minutes.
    pub minutes: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LeaderboardEntry {
    /// Their position in the match or on the leaderboard.
    pub place: u64,
    /// A unique ID that never changes.
    pub id: String,
    /// The name to show. It isn't unique, and can change at any time.
    pub nickname: String,
    /// The account's username. It's unique, but it can change.
    pub username: String,
    /// Account level.
    pub level: u64,
    /// The wins, kills or level the leaderboard is sorted by.
    pub value: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PlayerMatch {
    /// A unique ID that never changes.
    pub id: String,
    /// When the match ended, in UTC.
    pub ended_at: String,
    /// The mode's ID.
    pub mode: String,
    /// The map's ID.
    pub map: String,
    /// The length in minutes.
    pub minutes: f64,
    /// `win`, `loss`, `draw`, or `left` if they quit early.
    pub result: MatchResult,
    /// Each team's score. `None` in free-for-all.
    pub score: Option<HashMap<String, u64>>,
    /// The team's colour. `None` in free-for-all.
    pub team: Option<String>,
    /// Their position in the match or on the leaderboard.
    pub place: u64,
    pub kills: u64,
    pub deaths: u64,
    pub assists: u64,
    /// Damage dealt. For a weapon, the damage of a single shot.
    pub damage: f64,
    /// The share of hits that were headshots, from 0 to 1.
    pub headshot_rate: f64,
    /// The share of shots that hit, from 0 to 1.
    pub accuracy: f64,
    /// The ID of the weapon with the most kills, or `None`.
    pub top_weapon: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Match {
    /// A unique ID that never changes.
    pub id: String,
    /// When the match started, in UTC.
    pub started_at: String,
    /// The mode's ID.
    pub mode: String,
    /// The map's ID.
    pub map: String,
    /// `eu` or `us`.
    pub region: Region,
    /// The length in minutes.
    pub minutes: f64,
    /// How the match ended, for example `kill_limit` or `time`.
    pub ended_by: String,
    /// Each team's score. `None` in free-for-all.
    pub score: Option<HashMap<String, u64>>,
    /// The players in the match.
    pub players: Vec<MatchPlayer>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MatchPlayer {
    /// A unique ID that never changes. Missing on hidden profiles.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The name to show. It isn't unique, and can change at any time. Missing on hidden
    /// profiles.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    /// The team's colour. `None` in free-for-all.
    pub team: Option<String>,
    /// Their position in the match or on the leaderboard.
    pub place: u64,
    pub kills: u64,
    pub deaths: u64,
    pub assists: u64,
    /// Damage dealt. For a weapon, the damage of a single shot.
    pub damage: f64,
    /// Hits that were headshots.
    pub headshots: u64,
    /// `true` if their profile is hidden.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PlayerInMatch {
    /// A unique ID that never changes.
    pub id: String,
    /// The team's colour. `None` in free-for-all.
    pub team: Option<String>,
    /// `win`, `loss`, `draw`, or `left` if they quit early.
    pub result: MatchResult,
    /// Their position in the match or on the leaderboard.
    pub place: u64,
    pub kills: u64,
    pub deaths: u64,
    pub assists: u64,
    /// The most kills in a row without dying.
    pub best_streak: u64,
    /// Damage dealt. For a weapon, the damage of a single shot.
    pub damage: f64,
    /// Damage received.
    pub damage_taken: f64,
    /// How many shots hit each part of the body.
    pub landed: ShotsLanded,
    /// One entry for each weapon.
    pub weapons: Vec<MatchWeapon>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ShotsLanded {
    /// Damage from a headshot. In `landed`, shots that hit the head.
    pub head: f64,
    /// Damage from a body shot. In `landed`, shots that hit the body.
    pub body: u64,
    /// Shots that hit an arm or leg.
    pub limbs: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MatchWeapon {
    /// A unique ID that never changes.
    pub id: String,
    pub kills: u64,
    /// Shots fired.
    pub shots: u64,
    /// Shots that hit.
    pub hits: u64,
    /// Hits that were headshots.
    pub headshots: u64,
    /// Damage dealt. For a weapon, the damage of a single shot.
    pub damage: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Kill {
    /// Seconds since the match started.
    pub seconds: f64,
    /// The player ID of the killer. `None` if their profile is hidden.
    pub killer: Option<String>,
    /// The player ID of the victim. `None` if their profile is hidden.
    pub victim: Option<String>,
    /// The weapon's ID.
    pub weapon: String,
    /// Whether the final shot was a headshot.
    pub headshot: bool,
    /// The distance between the two players, in game units.
    pub distance: f64,
    /// `past` or `present`.
    pub era: Era,
    /// The killer's position, as `[x, y, z]`.
    pub from: [f64; 3],
    /// The victim's position, as `[x, y, z]`.
    pub to: [f64; 3],
    /// The IDs of players who got an assist. Left out if nobody did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assists: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Duel {
    /// The two players' IDs.
    pub players: [String; 2],
    /// Each player's kills against the other.
    pub kills: [u64; 2],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct WeaponUse {
    /// A unique ID that never changes.
    pub id: String,
    /// The share of players who used it in a match, from 0 to 1.
    pub use_rate: f64,
    /// The share of all kills made with it, from 0 to 1.
    pub kill_share: f64,
    /// The share of shots that hit, from 0 to 1.
    pub accuracy: f64,
    /// The share of hits that were headshots, from 0 to 1.
    pub headshot_rate: f64,
    /// Average damage dealt with it in a match.
    pub damage_per_match: f64,
    /// Average kills with it in a match.
    pub kills_per_match: f64,
    /// The share of matches won, from 0 to 1.
    pub win_rate: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct WeaponTrend {
    /// A unique ID that never changes.
    pub id: String,
    /// The number of days included.
    pub days: u64,
    /// One entry for each day.
    pub daily: Vec<WeaponDay>,
    /// One entry for each mode, or the IDs of the modes available.
    pub modes: Vec<WeaponInMode>,
    /// One entry for each map.
    pub maps: Vec<WeaponOnMap>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct WeaponDay {
    /// The day, in UTC.
    pub date: String,
    /// The share of all kills made with it, from 0 to 1.
    pub kill_share: f64,
    /// The share of shots that hit, from 0 to 1.
    pub accuracy: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct WeaponInMode {
    /// The mode's ID.
    pub mode: String,
    /// The share of all kills made with it, from 0 to 1.
    pub kill_share: f64,
    /// The share of shots that hit, from 0 to 1.
    pub accuracy: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct WeaponOnMap {
    /// The map's ID.
    pub map: String,
    /// The share of all kills made with it, from 0 to 1.
    pub kill_share: f64,
    /// The share of shots that hit, from 0 to 1.
    pub accuracy: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MapUse {
    /// The map's ID.
    pub map: String,
    /// The share of all matches, from 0 to 1.
    pub play_share: f64,
    /// The average length of a match.
    pub average_minutes: f64,
    /// Average kills a minute, across the whole match.
    pub kills_per_minute: f64,
    /// The ID of the weapon with the most kills, or `None`.
    pub top_weapon: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ModeUse {
    /// The mode's ID.
    pub mode: String,
    /// The share of all matches, from 0 to 1.
    pub play_share: f64,
    /// The average length of a match.
    pub average_minutes: f64,
    /// The average number of players in a match.
    pub average_players: f64,
    /// Average kills a minute, across the whole match.
    pub kills_per_minute: f64,
    /// The share of hits that were headshots, from 0 to 1.
    pub headshot_rate: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct QueueTime {
    /// The mode's ID.
    pub mode: String,
    /// `eu` or `us`.
    pub region: Region,
    /// The median wait, in seconds.
    pub median_seconds: f64,
    /// 90% of searches take less time than this.
    pub p90_seconds: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Weapon {
    /// A unique ID that never changes.
    pub id: String,
    /// The name shown in the game.
    pub name: String,
    /// `primary` or `secondary`.
    pub slot: Slot,
    /// Damage dealt. For a weapon, the damage of a single shot.
    pub damage: f64,
    /// How much a headshot multiplies damage by.
    pub headshot_multiplier: f64,
    /// How much an arm or leg shot multiplies damage by.
    pub limb_multiplier: f64,
    /// The furthest distance that does full damage.
    pub full_damage_to: f64,
    /// The distance where damage stops falling.
    pub min_damage_from: f64,
    /// The lowest damage a body shot can do at long range.
    pub min_damage: f64,
    /// Shots in a full magazine.
    pub magazine: u64,
    /// Rounds fired a minute.
    pub rounds_per_minute: u64,
    /// Seconds to reload from empty.
    pub reload_seconds: f64,
    /// Pellets fired by each shot. Only shotguns have this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pellets: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Damage {
    /// A unique ID that never changes.
    pub id: String,
    /// The distance between the two players, in game units.
    pub distance: f64,
    /// Damage from a headshot. In `landed`, shots that hit the head.
    pub head: f64,
    /// Damage from a body shot. In `landed`, shots that hit the body.
    pub body: u64,
    /// Damage from a shot to the arm or leg.
    pub limb: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Cosmetics {
    /// Every weapon skin.
    pub skins: Vec<Skin>,
    pub banners: Vec<Cosmetic>,
    pub titles: Vec<Cosmetic>,
    /// Banner effects.
    pub effects: Vec<Cosmetic>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Skin {
    /// A unique ID that never changes.
    pub id: String,
    /// The name shown in the game.
    pub name: String,
    /// The ID of the weapon it goes on.
    pub weapon: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Cosmetic {
    /// A unique ID that never changes.
    pub id: String,
    /// The name shown in the game.
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GameMap {
    /// A unique ID that never changes.
    pub id: String,
    /// The name shown in the game.
    pub name: String,
    /// One entry for each mode, or the IDs of the modes available.
    pub modes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Mode {
    /// A unique ID that never changes.
    pub id: String,
    /// The name shown in the game.
    pub name: String,
    /// The number of teams, or 0 for free-for-all.
    pub teams: u64,
    /// The kills needed to win.
    pub kill_limit: u64,
    /// The fewest players needed to start.
    pub players_to_start: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StoreItem {
    /// A unique ID that never changes.
    pub id: String,
    /// The name shown in the game.
    pub name: String,
    /// The type of item.
    #[serde(rename = "type")]
    pub kind: String,
    pub price: u64,
    /// `chrons` or `bytes`.
    pub currency: Currency,
    /// When it leaves the store, in UTC, or `None` if there's no date set.
    pub until: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Season {
    /// The name shown in the game.
    pub name: String,
    /// When it ends, in UTC.
    pub ends_at: String,
    /// The XP needed for each tier.
    pub xp_per_tier: u64,
    /// Every tier, in order.
    pub tiers: Vec<Tier>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Tier {
    /// The tier's number.
    pub tier: u64,
    /// The reward on the free track, or `None`.
    pub free: Option<Reward>,
    /// The reward on the premium track, or `None`.
    pub premium: Option<Reward>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Reward {
    /// The type of item.
    #[serde(rename = "type")]
    pub kind: String,
    /// The quantity. Left out for items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<u64>,
    /// The item's ID. Only on item rewards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PatchNote {
    /// The version number.
    pub version: String,
    /// The equipped title, or the title of a post.
    pub title: String,
    /// The type of item.
    #[serde(rename = "type")]
    pub kind: String,
    /// When it was published, in UTC.
    pub published_at: Option<String>,
    /// Damage from a body shot. In `landed`, shots that hit the body.
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Inventory {
    /// A unique ID that never changes.
    pub id: String,
    /// Weapon skins.
    pub skins: Vec<OwnedItem>,
    pub banners: Vec<OwnedItem>,
    pub titles: Vec<OwnedItem>,
    /// Banner effects.
    pub effects: Vec<OwnedItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OwnedItem {
    /// A unique ID that never changes.
    pub id: String,
    /// The name shown in the game.
    pub name: String,
    /// `prototype`, `enhanced`, `specialist`, `signature` or `artisan`.
    pub rarity: Rarity,
    /// When they got it, in UTC.
    pub since: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Loadouts {
    /// A unique ID that never changes.
    pub id: String,
    /// Their loadouts, in the same order as in the game.
    pub loadouts: Vec<Loadout>,
    /// The skin equipped on each weapon, by weapon ID.
    pub skins: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Loadout {
    /// The name the player gave it.
    pub name: String,
    /// The primary weapon's ID.
    pub primary: String,
    /// The secondary weapon's ID, or `None`.
    pub secondary: Option<String>,
    /// Whether this loadout is equipped.
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct App {
    /// Your app's ID, which is also its client ID.
    pub id: String,
    /// Your app's name.
    pub name: String,
    /// Your plan's ID.
    pub plan: String,
    /// The key's permissions.
    pub permissions: Vec<String>,
    /// Requests made this month by all of your apps.
    pub requests_this_month: u64,
    /// Requests left this month.
    pub requests_left: u64,
    /// When your monthly limit resets, in UTC.
    pub resets_at: String,
}

/// Unknown values are read as `Unknown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Era {
    Past,
    Present,
    #[serde(other)]
    Unknown,
}

impl fmt::Display for Era {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.serialize(f)
    }
}

/// Unknown values are read as `Unknown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Period {
    Week,
    All,
    #[serde(other)]
    Unknown,
}

impl fmt::Display for Period {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.serialize(f)
    }
}

/// Unknown values are read as `Unknown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Slot {
    Primary,
    Secondary,
    #[serde(other)]
    Unknown,
}

impl fmt::Display for Slot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.serialize(f)
    }
}

/// Unknown values are read as `Unknown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Currency {
    Chrons,
    Bytes,
    #[serde(other)]
    Unknown,
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.serialize(f)
    }
}

/// Unknown values are read as `Unknown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Rarity {
    Prototype,
    Enhanced,
    Specialist,
    Signature,
    Artisan,
    #[serde(other)]
    Unknown,
}

impl fmt::Display for Rarity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.serialize(f)
    }
}

/// Unknown values are read as `Unknown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Region {
    Eu,
    Us,
    #[serde(other)]
    Unknown,
}

impl fmt::Display for Region {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.serialize(f)
    }
}

/// Unknown values are read as `Unknown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum MatchResult {
    Win,
    Loss,
    Draw,
    Left,
    #[serde(other)]
    Unknown,
}

impl fmt::Display for MatchResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.serialize(f)
    }
}

/// Unknown values are read as `Unknown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Board {
    Wins,
    Kills,
    Level,
    #[serde(other)]
    Unknown,
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.serialize(f)
    }
}
