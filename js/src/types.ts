// Generated from the API reference. Do not edit.

export interface PlayerName {
  /** A unique ID that never changes. */
  id: string
  /** The name to show. It isn't unique, and can change at any time. */
  nickname: string
  /** The account's username. It's unique, but it can change. */
  username: string
}

export interface Player {
  /** A unique ID that never changes. */
  id: string
  /** The name to show. It isn't unique, and can change at any time. */
  nickname: string
  /** The account's username. It's unique, but it can change. */
  username: string
  /** Account level. */
  level: number
  /** The date they created their account. */
  memberSince: string
  /** The equipped banner, or `null`. */
  banner: string | null
  /** The equipped title, or the title of a post. */
  title: string | null
  /** The leaderboards they're currently in the top 100 of. */
  places: Place[]
}

export interface Place {
  /** The leaderboard's ID. */
  board: "wins" | "kills" | "level"
  /** `week` or `all`. */
  period: "week" | "all"
  /** Their position in the match or on the leaderboard. */
  place: number
}

export interface PlayerStats {
  /** A unique ID that never changes. */
  id: string
  /** Account level. */
  level: number
  /** Matches played, or a list of matches. */
  matches: number
  /** Matches won. */
  wins: number
  /** Matches lost. */
  losses: number
  /** Matches drawn. */
  draws: number
  /** The share of matches won, from 0 to 1. */
  winRate: number
  kills: number
  deaths: number
  assists: number
  /** Kills divided by deaths. */
  kd: number
  /** The share of shots that hit, from 0 to 1. */
  accuracy: number
  /** The share of hits that were headshots, from 0 to 1. */
  headshotRate: number
  /** The most kills in a row without dying. */
  bestStreak: number
  /** Hours spent in matches. */
  hoursPlayed: number
}

export interface PlayerWeapon {
  /** A unique ID that never changes. */
  id: string
  kills: number
  /** Shots fired. */
  shots: number
  /** Shots that hit. */
  hits: number
  /** The share of shots that hit, from 0 to 1. */
  accuracy: number
  /** Hits that were headshots. */
  headshots: number
  /** The share of hits that were headshots, from 0 to 1. */
  headshotRate: number
  /** Damage dealt. For a weapon, the damage of a single shot. */
  damage: number
}

export interface Career {
  /** A unique ID that never changes. */
  id: string
  /** Their best results in a single match. Each one is `null` until they have one. */
  bests: Bests
  /** One entry for each mode, or the IDs of the modes available. */
  modes: ModeRecord[]
  /** One entry for each map. */
  maps: MapRecord[]
}

export interface Bests {
  kills: number | null
  /** The most kills in a row without dying. */
  streak: number | null
  /** Damage dealt. For a weapon, the damage of a single shot. */
  damage: number | null
  /** Kills divided by deaths. */
  kd: number | null
  /** The share of shots that hit, from 0 to 1. */
  accuracy: number | null
}

export interface ModeRecord {
  /** The mode's ID. */
  mode: string
  /** Matches played, or a list of matches. */
  matches: number
  /** Matches won. */
  wins: number
  /** Kills divided by deaths. */
  kd: number
  /** The share of shots that hit, from 0 to 1. */
  accuracy: number
}

export interface MapRecord {
  /** The map's ID. */
  map: string
  /** Matches played, or a list of matches. */
  matches: number
  /** Matches won. */
  wins: number
  /** Kills divided by deaths. */
  kd: number
  /** The share of shots that hit, from 0 to 1. */
  accuracy: number
}

export interface Form {
  /** A unique ID that never changes. */
  id: string
  /** Their stats for the current week. */
  week: WeekStats
  /** Their latest results, newest first. */
  recent: ("win" | "loss" | "draw" | "left")[]
}

export interface WeekStats {
  /** Matches played, or a list of matches. */
  matches: number
  /** Matches won. */
  wins: number
  kills: number
  deaths: number
  /** The share of hits that were headshots, from 0 to 1. */
  headshotRate: number
  /** The length in minutes. */
  minutes: number
}

export interface LeaderboardEntry {
  /** Their position in the match or on the leaderboard. */
  place: number
  /** A unique ID that never changes. */
  id: string
  /** The name to show. It isn't unique, and can change at any time. */
  nickname: string
  /** The account's username. It's unique, but it can change. */
  username: string
  /** Account level. */
  level: number
  /** The wins, kills or level the leaderboard is sorted by. */
  value: number
}

export interface PlayerMatch {
  /** A unique ID that never changes. */
  id: string
  /** When the match ended, in UTC. */
  endedAt: string
  /** The mode's ID. */
  mode: string
  /** The map's ID. */
  map: string
  /** The length in minutes. */
  minutes: number
  /** `win`, `loss`, `draw`, or `left` if they quit early. */
  result: "win" | "loss" | "draw" | "left"
  /** Each team's score. `null` in free-for-all. */
  score: Record<string, number> | null
  /** The team's colour. `null` in free-for-all. */
  team: string | null
  /** Their position in the match or on the leaderboard. */
  place: number
  kills: number
  deaths: number
  assists: number
  /** Damage dealt. For a weapon, the damage of a single shot. */
  damage: number
  /** The share of hits that were headshots, from 0 to 1. */
  headshotRate: number
  /** The share of shots that hit, from 0 to 1. */
  accuracy: number
  /** The ID of the weapon with the most kills, or `null`. */
  topWeapon: string | null
}

export interface Match {
  /** A unique ID that never changes. */
  id: string
  /** When the match started, in UTC. */
  startedAt: string
  /** The mode's ID. */
  mode: string
  /** The map's ID. */
  map: string
  /** `eu` or `us`. */
  region: "eu" | "us"
  /** The length in minutes. */
  minutes: number
  /** How the match ended, for example `kill_limit` or `time`. */
  endedBy: string
  /** Each team's score. `null` in free-for-all. */
  score: Record<string, number> | null
  /** The players in the match. */
  players: MatchPlayer[]
}

export interface MatchPlayer {
  /** A unique ID that never changes. Missing on hidden profiles. */
  id?: string
  /** The name to show. It isn't unique, and can change at any time. Missing on hidden profiles. */
  nickname?: string
  /** The team's colour. `null` in free-for-all. */
  team: string | null
  /** Their position in the match or on the leaderboard. */
  place: number
  kills: number
  deaths: number
  assists: number
  /** Damage dealt. For a weapon, the damage of a single shot. */
  damage: number
  /** Hits that were headshots. */
  headshots: number
  /** `true` if their profile is hidden. */
  hidden?: true
}

export interface PlayerInMatch {
  /** A unique ID that never changes. */
  id: string
  /** The team's colour. `null` in free-for-all. */
  team: string | null
  /** `win`, `loss`, `draw`, or `left` if they quit early. */
  result: "win" | "loss" | "draw" | "left"
  /** Their position in the match or on the leaderboard. */
  place: number
  kills: number
  deaths: number
  assists: number
  /** The most kills in a row without dying. */
  bestStreak: number
  /** Damage dealt. For a weapon, the damage of a single shot. */
  damage: number
  /** Damage received. */
  damageTaken: number
  /** How many shots hit each part of the body. */
  landed: ShotsLanded
  /** One entry for each weapon. */
  weapons: MatchWeapon[]
}

export interface ShotsLanded {
  /** Damage from a headshot. In `landed`, shots that hit the head. */
  head: number
  /** Damage from a body shot. In `landed`, shots that hit the body. */
  body: number
  /** Shots that hit an arm or leg. */
  limbs: number
}

export interface MatchWeapon {
  /** A unique ID that never changes. */
  id: string
  kills: number
  /** Shots fired. */
  shots: number
  /** Shots that hit. */
  hits: number
  /** Hits that were headshots. */
  headshots: number
  /** Damage dealt. For a weapon, the damage of a single shot. */
  damage: number
}

export interface Kill {
  /** Seconds since the match started. */
  seconds: number
  /** The player ID of the killer. `null` if their profile is hidden. */
  killer: string | null
  /** The player ID of the victim. `null` if their profile is hidden. */
  victim: string | null
  /** The weapon's ID. */
  weapon: string
  /** Whether the final shot was a headshot. */
  headshot: boolean
  /** The distance between the two players, in game units. */
  distance: number
  /** `past` or `present`. */
  era: "past" | "present"
  /** The killer's position, as `[x, y, z]`. */
  from: [x: number, y: number, z: number]
  /** The victim's position, as `[x, y, z]`. */
  to: [x: number, y: number, z: number]
  /** The IDs of players who got an assist. Left out if nobody did. */
  assists?: string[]
}

export interface Duel {
  /** The two players' IDs. */
  players: [string, string]
  /** Each player's kills against the other. */
  kills: [number, number]
}

export interface WeaponUse {
  /** A unique ID that never changes. */
  id: string
  /** The share of players who used it in a match, from 0 to 1. */
  useRate: number
  /** The share of all kills made with it, from 0 to 1. */
  killShare: number
  /** The share of shots that hit, from 0 to 1. */
  accuracy: number
  /** The share of hits that were headshots, from 0 to 1. */
  headshotRate: number
  /** Average damage dealt with it in a match. */
  damagePerMatch: number
  /** Average kills with it in a match. */
  killsPerMatch: number
  /** The share of matches won, from 0 to 1. */
  winRate: number
}

export interface WeaponTrend {
  /** A unique ID that never changes. */
  id: string
  /** The number of days included. */
  days: number
  /** One entry for each day. */
  daily: WeaponDay[]
  /** One entry for each mode, or the IDs of the modes available. */
  modes: WeaponInMode[]
  /** One entry for each map. */
  maps: WeaponOnMap[]
}

export interface WeaponDay {
  /** The day, in UTC. */
  date: string
  /** The share of all kills made with it, from 0 to 1. */
  killShare: number
  /** The share of shots that hit, from 0 to 1. */
  accuracy: number
}

export interface WeaponInMode {
  /** The mode's ID. */
  mode: string
  /** The share of all kills made with it, from 0 to 1. */
  killShare: number
  /** The share of shots that hit, from 0 to 1. */
  accuracy: number
}

export interface WeaponOnMap {
  /** The map's ID. */
  map: string
  /** The share of all kills made with it, from 0 to 1. */
  killShare: number
  /** The share of shots that hit, from 0 to 1. */
  accuracy: number
}

export interface MapUse {
  /** The map's ID. */
  map: string
  /** The share of all matches, from 0 to 1. */
  playShare: number
  /** The average length of a match. */
  averageMinutes: number
  /** Average kills a minute, across the whole match. */
  killsPerMinute: number
  /** The ID of the weapon with the most kills, or `null`. */
  topWeapon: string | null
}

export interface ModeUse {
  /** The mode's ID. */
  mode: string
  /** The share of all matches, from 0 to 1. */
  playShare: number
  /** The average length of a match. */
  averageMinutes: number
  /** The average number of players in a match. */
  averagePlayers: number
  /** Average kills a minute, across the whole match. */
  killsPerMinute: number
  /** The share of hits that were headshots, from 0 to 1. */
  headshotRate: number
}

export interface QueueTime {
  /** The mode's ID. */
  mode: string
  /** `eu` or `us`. */
  region: "eu" | "us"
  /** The median wait, in seconds. */
  medianSeconds: number
  /** 90% of searches take less time than this. */
  p90Seconds: number
}

export interface Weapon {
  /** A unique ID that never changes. */
  id: string
  /** The name shown in the game. */
  name: string
  /** `primary` or `secondary`. */
  slot: "primary" | "secondary"
  /** Damage dealt. For a weapon, the damage of a single shot. */
  damage: number
  /** How much a headshot multiplies damage by. */
  headshotMultiplier: number
  /** How much an arm or leg shot multiplies damage by. */
  limbMultiplier: number
  /** The furthest distance that does full damage. */
  fullDamageTo: number
  /** The distance where damage stops falling. */
  minDamageFrom: number
  /** The lowest damage a body shot can do at long range. */
  minDamage: number
  /** Shots in a full magazine. */
  magazine: number
  /** Rounds fired a minute. */
  roundsPerMinute: number
  /** Seconds to reload from empty. */
  reloadSeconds: number
  /** Pellets fired by each shot. Only shotguns have this. */
  pellets?: number
}

export interface Damage {
  /** A unique ID that never changes. */
  id: string
  /** The distance between the two players, in game units. */
  distance: number
  /** Damage from a headshot. In `landed`, shots that hit the head. */
  head: number
  /** Damage from a body shot. In `landed`, shots that hit the body. */
  body: number
  /** Damage from a shot to the arm or leg. */
  limb: number
}

export interface Cosmetics {
  /** Every weapon skin. */
  skins: Skin[]
  banners: Cosmetic[]
  titles: Cosmetic[]
  /** Banner effects. */
  effects: Cosmetic[]
}

export interface Skin {
  /** A unique ID that never changes. */
  id: string
  /** The name shown in the game. */
  name: string
  /** The ID of the weapon it goes on. */
  weapon: string
}

export interface Cosmetic {
  /** A unique ID that never changes. */
  id: string
  /** The name shown in the game. */
  name: string
}

export interface GameMap {
  /** A unique ID that never changes. */
  id: string
  /** The name shown in the game. */
  name: string
  /** One entry for each mode, or the IDs of the modes available. */
  modes: string[]
}

export interface Mode {
  /** A unique ID that never changes. */
  id: string
  /** The name shown in the game. */
  name: string
  /** The number of teams, or 0 for free-for-all. */
  teams: number
  /** The kills needed to win. */
  killLimit: number
  /** The fewest players needed to start. */
  playersToStart: number
}

export interface StoreItem {
  /** A unique ID that never changes. */
  id: string
  /** The name shown in the game. */
  name: string
  /** The type of item. */
  type: string
  price: number
  /** `chrons` or `bytes`. */
  currency: "chrons" | "bytes"
  /** When it leaves the store, in UTC, or `null` if there's no date set. */
  until: string | null
}

export interface Season {
  /** The name shown in the game. */
  name: string
  /** When it ends, in UTC. */
  endsAt: string
  /** The XP needed for each tier. */
  xpPerTier: number
  /** Every tier, in order. */
  tiers: Tier[]
}

export interface Tier {
  /** The tier's number. */
  tier: number
  /** The reward on the free track, or `null`. */
  free: Reward | null
  /** The reward on the premium track, or `null`. */
  premium: Reward | null
}

export interface Reward {
  /** The type of item. */
  type: string
  /** The quantity. Left out for items. */
  amount?: number
  /** The item's ID. Only on item rewards. */
  item?: string
}

export interface PatchNote {
  /** The version number. */
  version: string
  /** The equipped title, or the title of a post. */
  title: string
  /** The type of item. */
  type: string
  /** When it was published, in UTC. */
  publishedAt: string | null
  /** Damage from a body shot. In `landed`, shots that hit the body. */
  body: string
}

export interface Inventory {
  /** A unique ID that never changes. */
  id: string
  /** Weapon skins. */
  skins: OwnedItem[]
  banners: OwnedItem[]
  titles: OwnedItem[]
  /** Banner effects. */
  effects: OwnedItem[]
}

export interface OwnedItem {
  /** A unique ID that never changes. */
  id: string
  /** The name shown in the game. */
  name: string
  /** `prototype`, `enhanced`, `specialist`, `signature` or `artisan`. */
  rarity: "prototype" | "enhanced" | "specialist" | "signature" | "artisan"
  /** When they got it, in UTC. */
  since: string
}

export interface Loadouts {
  /** A unique ID that never changes. */
  id: string
  /** Their loadouts, in the same order as in the game. */
  loadouts: Loadout[]
  /** The skin equipped on each weapon, by weapon ID. */
  skins: Record<string, string>
}

export interface Loadout {
  /** The name the player gave it. */
  name: string
  /** The primary weapon's ID. */
  primary: string
  /** The secondary weapon's ID, or `null`. */
  secondary: string | null
  /** Whether this loadout is equipped. */
  active: boolean
}

export interface App {
  /** Your app's ID, which is also its client ID. */
  id: string
  /** Your app's name. */
  name: string
  /** Your plan's ID. */
  plan: string
  /** The key's permissions. */
  permissions: string[]
  /** Requests made this month by all of your apps. */
  requestsThisMonth: number
  /** Requests left this month. */
  requestsLeft: number
  /** When your monthly limit resets, in UTC. */
  resetsAt: string
}
