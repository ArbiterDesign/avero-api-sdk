// Generated from the API reference. Do not edit.
import { encodeId, type ApiClient } from "./http.js"
import type { Paginator } from "./paginator.js"
import type {
  Career,
  Cosmetics,
  Damage,
  Duel,
  Form,
  GameMap,
  Inventory,
  Kill,
  LeaderboardEntry,
  Loadouts,
  MapUse,
  Match,
  Mode,
  ModeUse,
  PatchNote,
  Player,
  PlayerInMatch,
  PlayerMatch,
  PlayerName,
  PlayerStats,
  PlayerWeapon,
  QueueTime,
  Season,
  StoreItem,
  Weapon,
  WeaponTrend,
  WeaponUse
} from "./types.js"

export class Players {
  readonly #api: ApiClient

  /** @internal */
  constructor(api: ApiClient) {
    this.#api = api
  }

  /**
   * Search for players by username.
   *
   * Returns up to 10 players whose username starts with `name`, in alphabetical order. Capital
   * letters don't matter, and hidden profiles aren't included.
   * Save the ID when you get it, because usernames can change.
   */
  find(name: string): Promise<PlayerName[]> {
    return this.#api.list("/v1/u", "players", { name }, 60)
  }

  /**
   * A player's names, level, banner, title and leaderboard places.
   *
   * `places` has an entry for each leaderboard where the player is in the top 100. It's empty if
   * there aren't any.
   */
  get(playerId: string): Promise<Player> {
    return this.#api.get(`/v1/u/${encodeId(playerId)}`, {}, 60)
  }

  /**
   * A player's wins, K/D, accuracy, headshots and hours played.
   *
   * Covers every match the player has finished, and updates at the end of each one.
   */
  stats(playerId: string): Promise<PlayerStats> {
    return this.#api.get(`/v1/u/${encodeId(playerId)}/stats`, {}, 60)
  }

  /**
   * A player's stats with each weapon.
   *
   * Sorted by kills, highest first. Weapons the player has never fired are left out.
   */
  weapons(playerId: string): Promise<PlayerWeapon[]> {
    return this.#api.list(`/v1/u/${encodeId(playerId)}/weapons`, "weapons", {}, 60)
  }

  /**
   * A player's best results in a single match, and their record on each mode and map.
   *
   * Best results are from the last year. The best `accuracy` only counts matches where they fired
   * at least 25 shots.
   */
  career(playerId: string): Promise<Career> {
    return this.#api.get(`/v1/u/${encodeId(playerId)}/career`, {}, 60)
  }

  /**
   * A player's stats for this week, and their last 20 results.
   *
   * The week starts on Monday at 00:00 UTC. The newest result is first in `recent`.
   */
  form(playerId: string): Promise<Form> {
    return this.#api.get(`/v1/u/${encodeId(playerId)}/form`, {}, 60)
  }

  /**
   * The top 100 players by wins, kills or level.
   *
   * Updated every five minutes. If a player on the board has a hidden profile, their place is
   * skipped.
   */
  leaderboard(
    board: "wins" | "kills" | "level",
    options: {
      /** `week` for this week or `all` for all time. The default is `all`. */
      period?: "week" | "all"
    } = {}
  ): Promise<LeaderboardEntry[]> {
    return this.#api.list(`/v1/leaderboards/${encodeId(board)}`, "entries", options, 300)
  }

  /**
   * A player's matches from the last year.
   *
   * Newest first, with 20 to a page. Use a match's `id` to get its full scoreboard.
   */
  matches(
    playerId: string,
    options: {
      /** Only include this mode, for example `3v3v3` or `ffa`. */
      mode?: string
      /** Only include this map. Takes an ID from `/v1/maps`. */
      map?: string
    } = {}
  ): Paginator<PlayerMatch> {
    return this.#api.paginate(`/v1/u/${encodeId(playerId)}/matches`, "matches", options, 60)
  }
}

export class Matches {
  readonly #api: ApiClient

  /** @internal */
  constructor(api: ApiClient) {
    this.#api = api
  }

  /**
   * The full scoreboard for a match.
   *
   * Players are listed in the order they finished. A player with a hidden profile has `hidden` set
   * to `true`, and no ID or names.
   */
  get(matchId: string): Promise<Match> {
    return this.#api.get(`/v1/matches/${encodeId(matchId)}`, {}, 86400)
  }

  /**
   * One player's result in a match, broken down by weapon.
   *
   * Includes where their shots landed and how much damage they took.
   */
  player(matchId: string, playerId: string): Promise<PlayerInMatch> {
    return this.#api.get(`/v1/matches/${encodeId(matchId)}/u/${encodeId(playerId)}`, {}, 86400)
  }

  /**
   * Every kill in a match, in order, with its position.
   *
   * `from` is where the killer was and `to` is where the victim was, as `[x, y, z]`. The y axis
   * points up.
   * `era` is `past` or `present`. The map has a different layout in each.
   */
  kills(
    matchId: string,
    options: {
      /** Only include this player's kills and deaths. Takes a player ID. */
      player?: string
      /** Only include kills with this weapon. Takes a weapon ID. */
      weapon?: string
    } = {}
  ): Promise<Kill[]> {
    return this.#api.list(`/v1/matches/${encodeId(matchId)}/kills`, "kills", options, 86400)
  }

  /**
   * How many times each pair of players killed each other.
   *
   * The two numbers in `kills` are in the same order as `players`. Pairs with no kills between
   * them are left out.
   */
  duels(matchId: string): Promise<Duel[]> {
    return this.#api.list(`/v1/matches/${encodeId(matchId)}/duels`, "duels", {}, 86400)
  }
}

export class Stats {
  readonly #api: ApiClient

  /** @internal */
  constructor(api: ApiClient) {
    this.#api = api
  }

  /** Usage, accuracy and win rate for each weapon. */
  weapons(
    options: {
      /** How many days to include: `7`, `30` or `90`. The default is `30`. */
      days?: 7 | 30 | 90
      /** Only include this mode, for example `3v3v3` or `ffa`. */
      mode?: string
      /** Only include this map. Takes an ID from `/v1/maps`. */
      map?: string
    } = {}
  ): Promise<WeaponUse[]> {
    return this.#api.list("/v1/stats/weapons", "weapons", options, 3600)
  }

  /** One weapon's stats by day, mode and map. */
  weapon(
    weaponId: string,
    options: {
      /** How many days to include: `7`, `30` or `90`. The default is `30`. */
      days?: 7 | 30 | 90
    } = {}
  ): Promise<WeaponTrend> {
    return this.#api.get(`/v1/stats/weapons/${encodeId(weaponId)}`, options, 3600)
  }

  /** Play rate, match length and top weapon for each map. */
  maps(
    options: {
      /** How many days to include: `7`, `30` or `90`. The default is `30`. */
      days?: 7 | 30 | 90
      /** Only include this mode, for example `3v3v3` or `ffa`. */
      mode?: string
    } = {}
  ): Promise<MapUse[]> {
    return this.#api.list("/v1/stats/maps", "maps", options, 3600)
  }

  /** Play rate, match length and player count for each mode. */
  modes(
    options: {
      /** How many days to include: `7`, `30` or `90`. The default is `30`. */
      days?: 7 | 30 | 90
      /** Only include this map. Takes an ID from `/v1/maps`. */
      map?: string
    } = {}
  ): Promise<ModeUse[]> {
    return this.#api.list("/v1/stats/modes", "modes", options, 3600)
  }

  /**
   * How long players wait for a match.
   *
   * Half of searches finish within `medianSeconds`, and 90% finish within `p90Seconds`.
   */
  queue(
    options: {
      /** How many days to include: `7`, `30` or `90`. The default is `30`. */
      days?: 7 | 30 | 90
      /** Only include this mode, for example `3v3v3` or `ffa`. */
      mode?: string
      /** Only include this region, `eu` or `us`. */
      region?: "eu" | "us"
    } = {}
  ): Promise<QueueTime[]> {
    return this.#api.list("/v1/stats/queue", "queues", options, 3600)
  }
}

export class Game {
  readonly #api: ApiClient

  /** @internal */
  constructor(api: ApiClient) {
    this.#api = api
  }

  /**
   * Every weapon, with its damage, range, fire rate and reload time.
   *
   * These are the values the game is using at the moment. They update as soon as a weapon is
   * changed.
   */
  weapons(): Promise<Weapon[]> {
    return this.#api.list("/v1/weapons", "weapons", {}, 3600)
  }

  /** One weapon's damage, range, fire rate and reload time. */
  weapon(weaponId: string): Promise<Weapon> {
    return this.#api.get(`/v1/weapons/${encodeId(weaponId)}`, {}, 3600)
  }

  /**
   * The damage a weapon does at a given distance.
   *
   * Calculated in the same way as the game. For shotguns, it's the damage of a single pellet.
   */
  damage(
    weaponId: string,
    options: {
      /** How far away the target is, from 0 to 1000. */
      distance?: number
    } = {}
  ): Promise<Damage> {
    return this.#api.get(`/v1/weapons/${encodeId(weaponId)}/damage`, options, 3600)
  }

  /** Every weapon skin, banner and title. */
  cosmetics(): Promise<Cosmetics> {
    return this.#api.get("/v1/cosmetics", {}, 3600)
  }

  /** Every map, and the modes you can play on it. */
  maps(): Promise<GameMap[]> {
    return this.#api.list("/v1/maps", "maps", {}, 3600)
  }

  /** Every mode, with its teams, kill limit and minimum players. */
  modes(): Promise<Mode[]> {
    return this.#api.list("/v1/modes", "modes", {}, 3600)
  }

  /** Everything in the store at the moment. */
  shop(): Promise<StoreItem[]> {
    return this.#api.list("/v1/shop", "items", {}, 300)
  }

  /**
   * The current season and its battle pass rewards.
   *
   * Returns a `404` when there isn't a season running.
   */
  season(): Promise<Season> {
    return this.#api.get("/v1/season", {}, 3600)
  }

  /** The patch notes for each update, newest first. */
  patchNotes(): Paginator<PatchNote> {
    return this.#api.paginate("/v1/patch-notes", "patchNotes", {}, 3600)
  }
}

export class PlayerResource {
  readonly #api: ApiClient
  readonly id: string

  /** @internal */
  constructor(api: ApiClient, id: string) {
    this.#api = api
    this.id = id
  }

  /**
   * A player's names, level, banner, title and leaderboard places.
   *
   * `places` has an entry for each leaderboard where the player is in the top 100. It's empty if
   * there aren't any.
   */
  profile(): Promise<Player> {
    return this.#api.get(`/v1/u/${encodeId(this.id)}`)
  }

  /**
   * A player's wins, K/D, accuracy, headshots and hours played.
   *
   * Covers every match the player has finished, and updates at the end of each one.
   */
  stats(): Promise<PlayerStats> {
    return this.#api.get(`/v1/u/${encodeId(this.id)}/stats`)
  }

  /**
   * A player's stats with each weapon.
   *
   * Sorted by kills, highest first. Weapons the player has never fired are left out.
   */
  weapons(): Promise<PlayerWeapon[]> {
    return this.#api.list(`/v1/u/${encodeId(this.id)}/weapons`, "weapons")
  }

  /**
   * A player's best results in a single match, and their record on each mode and map.
   *
   * Best results are from the last year. The best `accuracy` only counts matches where they fired
   * at least 25 shots.
   */
  career(): Promise<Career> {
    return this.#api.get(`/v1/u/${encodeId(this.id)}/career`)
  }

  /**
   * A player's stats for this week, and their last 20 results.
   *
   * The week starts on Monday at 00:00 UTC. The newest result is first in `recent`.
   */
  form(): Promise<Form> {
    return this.#api.get(`/v1/u/${encodeId(this.id)}/form`)
  }

  /**
   * The skins, banners and titles a player owns.
   *
   * `id` has to match the OAuth token. It's the `player_id` from the token response.
   */
  inventory(): Promise<Inventory> {
    return this.#api.get(`/v1/u/${encodeId(this.id)}/inventory`)
  }

  /** A player's loadouts, and the skins equipped on their weapons. */
  loadouts(): Promise<Loadouts> {
    return this.#api.get(`/v1/u/${encodeId(this.id)}/loadouts`)
  }
}
