// Generated from the API reference. Do not edit.
use crate::error::Error;
use crate::http::{ApiClient, Query, encode_id, text};
use crate::paginator::Paginator;
use crate::sign_in::SignedInPlayer;
use crate::types::{
    Board, Career, Cosmetics, Damage, Duel, Form, GameMap, Inventory, Kill, LeaderboardEntry,
    Loadouts, MapUse, Match, Mode, ModeUse, PatchNote, Period, Player, PlayerInMatch, PlayerMatch,
    PlayerName, PlayerStats, PlayerWeapon, QueueTime, Region, Season, StoreItem, Weapon,
    WeaponTrend, WeaponUse,
};

#[derive(Clone, Copy)]
pub struct Players<'a> {
    pub(crate) api: &'a ApiClient,
}

impl Players<'_> {
    /// Search for players by username.
    ///
    /// Returns up to 10 players whose username starts with `name`, in alphabetical order. Capital
    /// letters don't matter, and hidden profiles aren't included.
    /// Save the ID when you get it, because usernames can change.
    pub async fn find(self, name: &str) -> Result<Vec<PlayerName>, Error> {
        let path = "/v1/u";
        let query = vec![("name", Some(name.to_owned()))];
        self.api.list(path, "players", query, 60).await
    }

    /// A player's names, level, banner, title and leaderboard places.
    ///
    /// `places` has an entry for each leaderboard where the player is in the top 100. It's empty if
    /// there aren't any.
    pub async fn get(self, player_id: &str) -> Result<Player, Error> {
        let path = format!("/v1/u/{}", encode_id(player_id));
        self.api.get(path, Query::new(), 60).await
    }

    /// A player's wins, K/D, accuracy, headshots and hours played.
    ///
    /// Covers every match the player has finished, and updates at the end of each one.
    pub async fn stats(self, player_id: &str) -> Result<PlayerStats, Error> {
        let path = format!("/v1/u/{}/stats", encode_id(player_id));
        self.api.get(path, Query::new(), 60).await
    }

    /// A player's stats with each weapon.
    ///
    /// Sorted by kills, highest first. Weapons the player has never fired are left out.
    pub async fn weapons(self, player_id: &str) -> Result<Vec<PlayerWeapon>, Error> {
        let path = format!("/v1/u/{}/weapons", encode_id(player_id));
        self.api.list(path, "weapons", Query::new(), 60).await
    }

    /// A player's best results in a single match, and their record on each mode and map.
    ///
    /// Best results are from the last year. The best `accuracy` only counts matches where they
    /// fired at least 25 shots.
    pub async fn career(self, player_id: &str) -> Result<Career, Error> {
        let path = format!("/v1/u/{}/career", encode_id(player_id));
        self.api.get(path, Query::new(), 60).await
    }

    /// A player's stats for this week, and their last 20 results.
    ///
    /// The week starts on Monday at 00:00 UTC. The newest result is first in `recent`.
    pub async fn form(self, player_id: &str) -> Result<Form, Error> {
        let path = format!("/v1/u/{}/form", encode_id(player_id));
        self.api.get(path, Query::new(), 60).await
    }

    /// The top 100 players by wins, kills or level.
    ///
    /// Updated every five minutes. If a player on the board has a hidden profile, their place is
    /// skipped.
    pub async fn leaderboard(
        self,
        board: Board,
        options: PlayerLeaderboardOptions,
    ) -> Result<Vec<LeaderboardEntry>, Error> {
        let path = format!("/v1/leaderboards/{}", encode_id(&board.to_string()));
        let query = vec![("period", text(options.period))];
        self.api.list(path, "entries", query, 300).await
    }

    /// A player's matches from the last year.
    ///
    /// Newest first, with 20 to a page. Use a match's `id` to get its full scoreboard.
    pub fn matches(self, player_id: &str, options: PlayerMatchesOptions) -> Paginator<PlayerMatch> {
        let path = format!("/v1/u/{}/matches", encode_id(player_id));
        let query = vec![("mode", text(options.mode)), ("map", text(options.map))];
        self.api.paginate(path, "matches", query, 60)
    }
}

#[derive(Clone, Copy)]
pub struct Matches<'a> {
    pub(crate) api: &'a ApiClient,
}

impl Matches<'_> {
    /// The full scoreboard for a match.
    ///
    /// Players are listed in the order they finished. A player with a hidden profile has `hidden`
    /// set to `true`, and no ID or names.
    pub async fn get(self, match_id: &str) -> Result<Match, Error> {
        let path = format!("/v1/matches/{}", encode_id(match_id));
        self.api.get(path, Query::new(), 86400).await
    }

    /// One player's result in a match, broken down by weapon.
    ///
    /// Includes where their shots landed and how much damage they took.
    pub async fn player(self, match_id: &str, player_id: &str) -> Result<PlayerInMatch, Error> {
        let path = format!(
            "/v1/matches/{}/u/{}",
            encode_id(match_id),
            encode_id(player_id),
        );
        self.api.get(path, Query::new(), 86400).await
    }

    /// Every kill in a match, in order, with its position.
    ///
    /// `from` is where the killer was and `to` is where the victim was, as `[x, y, z]`. The y axis
    /// points up.
    /// `era` is `past` or `present`. The map has a different layout in each.
    pub async fn kills(
        self,
        match_id: &str,
        options: MatchKillsOptions,
    ) -> Result<Vec<Kill>, Error> {
        let path = format!("/v1/matches/{}/kills", encode_id(match_id));
        let query = vec![
            ("player", text(options.player)),
            ("weapon", text(options.weapon)),
        ];
        self.api.list(path, "kills", query, 86400).await
    }

    /// How many times each pair of players killed each other.
    ///
    /// The two numbers in `kills` are in the same order as `players`. Pairs with no kills between
    /// them are left out.
    pub async fn duels(self, match_id: &str) -> Result<Vec<Duel>, Error> {
        let path = format!("/v1/matches/{}/duels", encode_id(match_id));
        self.api.list(path, "duels", Query::new(), 86400).await
    }
}

#[derive(Clone, Copy)]
pub struct Stats<'a> {
    pub(crate) api: &'a ApiClient,
}

impl Stats<'_> {
    /// Usage, accuracy and win rate for each weapon.
    pub async fn weapons(self, options: StatsWeaponsOptions) -> Result<Vec<WeaponUse>, Error> {
        let path = "/v1/stats/weapons";
        let query = vec![
            ("days", text(options.days)),
            ("mode", text(options.mode)),
            ("map", text(options.map)),
        ];
        self.api.list(path, "weapons", query, 3600).await
    }

    /// One weapon's stats by day, mode and map.
    pub async fn weapon(
        self,
        weapon_id: &str,
        options: StatsWeaponOptions,
    ) -> Result<WeaponTrend, Error> {
        let path = format!("/v1/stats/weapons/{}", encode_id(weapon_id));
        let query = vec![("days", text(options.days))];
        self.api.get(path, query, 3600).await
    }

    /// Play rate, match length and top weapon for each map.
    pub async fn maps(self, options: StatsMapsOptions) -> Result<Vec<MapUse>, Error> {
        let path = "/v1/stats/maps";
        let query = vec![("days", text(options.days)), ("mode", text(options.mode))];
        self.api.list(path, "maps", query, 3600).await
    }

    /// Play rate, match length and player count for each mode.
    pub async fn modes(self, options: StatsModesOptions) -> Result<Vec<ModeUse>, Error> {
        let path = "/v1/stats/modes";
        let query = vec![("days", text(options.days)), ("map", text(options.map))];
        self.api.list(path, "modes", query, 3600).await
    }

    /// How long players wait for a match.
    ///
    /// Half of searches finish within `medianSeconds`, and 90% finish within `p90Seconds`.
    pub async fn queue(self, options: StatsQueueOptions) -> Result<Vec<QueueTime>, Error> {
        let path = "/v1/stats/queue";
        let query = vec![
            ("days", text(options.days)),
            ("mode", text(options.mode)),
            ("region", text(options.region)),
        ];
        self.api.list(path, "queues", query, 3600).await
    }
}

#[derive(Clone, Copy)]
pub struct Game<'a> {
    pub(crate) api: &'a ApiClient,
}

impl Game<'_> {
    /// Every weapon, with its damage, range, fire rate and reload time.
    ///
    /// These are the values the game is using at the moment. They update as soon as a weapon is
    /// changed.
    pub async fn weapons(self) -> Result<Vec<Weapon>, Error> {
        let path = "/v1/weapons";
        self.api.list(path, "weapons", Query::new(), 3600).await
    }

    /// One weapon's damage, range, fire rate and reload time.
    pub async fn weapon(self, weapon_id: &str) -> Result<Weapon, Error> {
        let path = format!("/v1/weapons/{}", encode_id(weapon_id));
        self.api.get(path, Query::new(), 3600).await
    }

    /// The damage a weapon does at a given distance.
    ///
    /// Calculated in the same way as the game. For shotguns, it's the damage of a single pellet.
    pub async fn damage(
        self,
        weapon_id: &str,
        options: GameDamageOptions,
    ) -> Result<Damage, Error> {
        let path = format!("/v1/weapons/{}/damage", encode_id(weapon_id));
        let query = vec![("distance", text(options.distance))];
        self.api.get(path, query, 3600).await
    }

    /// Every weapon skin, banner and title.
    pub async fn cosmetics(self) -> Result<Cosmetics, Error> {
        let path = "/v1/cosmetics";
        self.api.get(path, Query::new(), 3600).await
    }

    /// Every map, and the modes you can play on it.
    pub async fn maps(self) -> Result<Vec<GameMap>, Error> {
        let path = "/v1/maps";
        self.api.list(path, "maps", Query::new(), 3600).await
    }

    /// Every mode, with its teams, kill limit and minimum players.
    pub async fn modes(self) -> Result<Vec<Mode>, Error> {
        let path = "/v1/modes";
        self.api.list(path, "modes", Query::new(), 3600).await
    }

    /// Everything in the store at the moment.
    pub async fn shop(self) -> Result<Vec<StoreItem>, Error> {
        let path = "/v1/shop";
        self.api.list(path, "items", Query::new(), 300).await
    }

    /// The current season and its battle pass rewards.
    ///
    /// Returns a `404` when there isn't a season running.
    pub async fn season(self) -> Result<Season, Error> {
        let path = "/v1/season";
        self.api.get(path, Query::new(), 3600).await
    }

    /// The patch notes for each update, newest first.
    pub fn patch_notes(self) -> Paginator<PatchNote> {
        let path = "/v1/patch-notes";
        self.api.paginate(path, "patchNotes", Query::new(), 3600)
    }
}

impl SignedInPlayer {
    /// A player's names, level, banner, title and leaderboard places.
    ///
    /// `places` has an entry for each leaderboard where the player is in the top 100. It's empty if
    /// there aren't any.
    pub async fn profile(&self) -> Result<Player, Error> {
        let path = format!("/v1/u/{}", encode_id(&self.id));
        self.api.get(path, Query::new(), 0).await
    }

    /// A player's wins, K/D, accuracy, headshots and hours played.
    ///
    /// Covers every match the player has finished, and updates at the end of each one.
    pub async fn stats(&self) -> Result<PlayerStats, Error> {
        let path = format!("/v1/u/{}/stats", encode_id(&self.id));
        self.api.get(path, Query::new(), 0).await
    }

    /// A player's stats with each weapon.
    ///
    /// Sorted by kills, highest first. Weapons the player has never fired are left out.
    pub async fn weapons(&self) -> Result<Vec<PlayerWeapon>, Error> {
        let path = format!("/v1/u/{}/weapons", encode_id(&self.id));
        self.api.list(path, "weapons", Query::new(), 0).await
    }

    /// A player's best results in a single match, and their record on each mode and map.
    ///
    /// Best results are from the last year. The best `accuracy` only counts matches where they
    /// fired at least 25 shots.
    pub async fn career(&self) -> Result<Career, Error> {
        let path = format!("/v1/u/{}/career", encode_id(&self.id));
        self.api.get(path, Query::new(), 0).await
    }

    /// A player's stats for this week, and their last 20 results.
    ///
    /// The week starts on Monday at 00:00 UTC. The newest result is first in `recent`.
    pub async fn form(&self) -> Result<Form, Error> {
        let path = format!("/v1/u/{}/form", encode_id(&self.id));
        self.api.get(path, Query::new(), 0).await
    }

    /// The skins, banners and titles a player owns.
    ///
    /// `id` has to match the OAuth token. It's the `player_id` from the token response.
    pub async fn inventory(&self) -> Result<Inventory, Error> {
        let path = format!("/v1/u/{}/inventory", encode_id(&self.id));
        self.api.get(path, Query::new(), 0).await
    }

    /// A player's loadouts, and the skins equipped on their weapons.
    pub async fn loadouts(&self) -> Result<Loadouts, Error> {
        let path = format!("/v1/u/{}/loadouts", encode_id(&self.id));
        self.api.get(path, Query::new(), 0).await
    }
}

/// Options for [`Players::leaderboard`].
#[derive(Debug, Clone, Default)]
pub struct PlayerLeaderboardOptions {
    /// `week` for this week or `all` for all time. The default is `all`.
    pub period: Option<Period>,
}

/// Options for [`Players::matches`].
#[derive(Debug, Clone, Default)]
pub struct PlayerMatchesOptions {
    /// Only include this mode, for example `3v3v3` or `ffa`.
    pub mode: Option<String>,
    /// Only include this map. Takes an ID from `/v1/maps`.
    pub map: Option<String>,
}

/// Options for [`Matches::kills`].
#[derive(Debug, Clone, Default)]
pub struct MatchKillsOptions {
    /// Only include this player's kills and deaths. Takes a player ID.
    pub player: Option<String>,
    /// Only include kills with this weapon. Takes a weapon ID.
    pub weapon: Option<String>,
}

/// Options for [`Stats::weapons`].
#[derive(Debug, Clone, Default)]
pub struct StatsWeaponsOptions {
    /// How many days to include: `7`, `30` or `90`. The default is `30`.
    pub days: Option<u32>,
    /// Only include this mode, for example `3v3v3` or `ffa`.
    pub mode: Option<String>,
    /// Only include this map. Takes an ID from `/v1/maps`.
    pub map: Option<String>,
}

/// Options for [`Stats::weapon`].
#[derive(Debug, Clone, Default)]
pub struct StatsWeaponOptions {
    /// How many days to include: `7`, `30` or `90`. The default is `30`.
    pub days: Option<u32>,
}

/// Options for [`Stats::maps`].
#[derive(Debug, Clone, Default)]
pub struct StatsMapsOptions {
    /// How many days to include: `7`, `30` or `90`. The default is `30`.
    pub days: Option<u32>,
    /// Only include this mode, for example `3v3v3` or `ffa`.
    pub mode: Option<String>,
}

/// Options for [`Stats::modes`].
#[derive(Debug, Clone, Default)]
pub struct StatsModesOptions {
    /// How many days to include: `7`, `30` or `90`. The default is `30`.
    pub days: Option<u32>,
    /// Only include this map. Takes an ID from `/v1/maps`.
    pub map: Option<String>,
}

/// Options for [`Stats::queue`].
#[derive(Debug, Clone, Default)]
pub struct StatsQueueOptions {
    /// How many days to include: `7`, `30` or `90`. The default is `30`.
    pub days: Option<u32>,
    /// Only include this mode, for example `3v3v3` or `ffa`.
    pub mode: Option<String>,
    /// Only include this region, `eu` or `us`.
    pub region: Option<Region>,
}

/// Options for [`Game::damage`].
#[derive(Debug, Clone, Default)]
pub struct GameDamageOptions {
    /// How far away the target is, from 0 to 1000.
    pub distance: Option<f64>,
}
