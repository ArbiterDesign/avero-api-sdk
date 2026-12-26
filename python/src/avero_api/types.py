# Generated from the API reference. Do not edit.
"""Response types."""

from __future__ import annotations

import sys
from typing import Literal, TypedDict

if sys.version_info >= (3, 11):
    from typing import NotRequired
else:
    from typing_extensions import NotRequired


class PlayerName(TypedDict):
    id: str
    """A unique ID that never changes."""
    nickname: str
    """The name to show. It isn't unique, and can change at any time."""
    username: str
    """The account's username. It's unique, but it can change."""


class Place(TypedDict):
    board: Literal["wins", "kills", "level"]
    """The leaderboard's ID."""
    period: Literal["week", "all"]
    """``week`` or ``all``."""
    place: int
    """Their position in the match or on the leaderboard."""


class Player(TypedDict):
    id: str
    """A unique ID that never changes."""
    nickname: str
    """The name to show. It isn't unique, and can change at any time."""
    username: str
    """The account's username. It's unique, but it can change."""
    level: int
    """Account level."""
    memberSince: str
    """The date they created their account."""
    banner: str | None
    """The equipped banner, or ``None``."""
    title: str | None
    """The equipped title, or the title of a post."""
    places: list[Place]
    """The leaderboards they're currently in the top 100 of."""


class PlayerStats(TypedDict):
    id: str
    """A unique ID that never changes."""
    level: int
    """Account level."""
    matches: int
    """Matches played, or a list of matches."""
    wins: int
    """Matches won."""
    losses: int
    """Matches lost."""
    draws: int
    """Matches drawn."""
    winRate: float
    """The share of matches won, from 0 to 1."""
    kills: int
    deaths: int
    assists: int
    kd: float
    """Kills divided by deaths."""
    accuracy: float
    """The share of shots that hit, from 0 to 1."""
    headshotRate: float
    """The share of hits that were headshots, from 0 to 1."""
    bestStreak: int
    """The most kills in a row without dying."""
    hoursPlayed: float
    """Hours spent in matches."""


class PlayerWeapon(TypedDict):
    id: str
    """A unique ID that never changes."""
    kills: int
    shots: int
    """Shots fired."""
    hits: int
    """Shots that hit."""
    accuracy: float
    """The share of shots that hit, from 0 to 1."""
    headshots: int
    """Hits that were headshots."""
    headshotRate: float
    """The share of hits that were headshots, from 0 to 1."""
    damage: int
    """Damage dealt. For a weapon, the damage of a single shot."""


class Bests(TypedDict):
    kills: int | None
    streak: int | None
    """The most kills in a row without dying."""
    damage: int | None
    """Damage dealt. For a weapon, the damage of a single shot."""
    kd: float | None
    """Kills divided by deaths."""
    accuracy: float | None
    """The share of shots that hit, from 0 to 1."""


class ModeRecord(TypedDict):
    mode: str
    """The mode's ID."""
    matches: int
    """Matches played, or a list of matches."""
    wins: int
    """Matches won."""
    kd: float
    """Kills divided by deaths."""
    accuracy: float
    """The share of shots that hit, from 0 to 1."""


class MapRecord(TypedDict):
    map: str
    """The map's ID."""
    matches: int
    """Matches played, or a list of matches."""
    wins: int
    """Matches won."""
    kd: float
    """Kills divided by deaths."""
    accuracy: float
    """The share of shots that hit, from 0 to 1."""


class Career(TypedDict):
    id: str
    """A unique ID that never changes."""
    bests: Bests
    """Their best results in a single match. Each one is ``None`` until they have one."""
    modes: list[ModeRecord]
    """One entry for each mode, or the IDs of the modes available."""
    maps: list[MapRecord]
    """One entry for each map."""


class WeekStats(TypedDict):
    matches: int
    """Matches played, or a list of matches."""
    wins: int
    """Matches won."""
    kills: int
    deaths: int
    headshotRate: float
    """The share of hits that were headshots, from 0 to 1."""
    minutes: float
    """The length in minutes."""


class Form(TypedDict):
    id: str
    """A unique ID that never changes."""
    week: WeekStats
    """Their stats for the current week."""
    recent: list[Literal["win", "loss", "draw", "left"]]
    """Their latest results, newest first."""


class LeaderboardEntry(TypedDict):
    place: int
    """Their position in the match or on the leaderboard."""
    id: str
    """A unique ID that never changes."""
    nickname: str
    """The name to show. It isn't unique, and can change at any time."""
    username: str
    """The account's username. It's unique, but it can change."""
    level: int
    """Account level."""
    value: int
    """The wins, kills or level the leaderboard is sorted by."""


class PlayerMatch(TypedDict):
    id: str
    """A unique ID that never changes."""
    endedAt: str
    """When the match ended, in UTC."""
    mode: str
    """The mode's ID."""
    map: str
    """The map's ID."""
    minutes: float
    """The length in minutes."""
    result: Literal["win", "loss", "draw", "left"]
    """``win``, ``loss``, ``draw``, or ``left`` if they quit early."""
    score: dict[str, int] | None
    """Each team's score. ``None`` in free-for-all."""
    team: str | None
    """The team's colour. ``None`` in free-for-all."""
    place: int
    """Their position in the match or on the leaderboard."""
    kills: int
    deaths: int
    assists: int
    damage: int
    """Damage dealt. For a weapon, the damage of a single shot."""
    headshotRate: float
    """The share of hits that were headshots, from 0 to 1."""
    accuracy: float
    """The share of shots that hit, from 0 to 1."""
    topWeapon: str | None
    """The ID of the weapon with the most kills, or ``None``."""


class MatchPlayer(TypedDict):
    id: NotRequired[str]
    """A unique ID that never changes. Missing on hidden profiles."""
    nickname: NotRequired[str]
    """The name to show. It isn't unique, and can change at any time. Missing on hidden profiles."""
    team: str | None
    """The team's colour. ``None`` in free-for-all."""
    place: int
    """Their position in the match or on the leaderboard."""
    kills: int
    deaths: int
    assists: int
    damage: int
    """Damage dealt. For a weapon, the damage of a single shot."""
    headshots: int
    """Hits that were headshots."""
    hidden: NotRequired[Literal[True]]
    """``True`` if their profile is hidden."""


class Match(TypedDict):
    id: str
    """A unique ID that never changes."""
    startedAt: str
    """When the match started, in UTC."""
    mode: str
    """The mode's ID."""
    map: str
    """The map's ID."""
    region: Literal["eu", "us"]
    """``eu`` or ``us``."""
    minutes: float
    """The length in minutes."""
    endedBy: str
    """How the match ended, for example ``kill_limit`` or ``time``."""
    score: dict[str, int] | None
    """Each team's score. ``None`` in free-for-all."""
    players: list[MatchPlayer]
    """The players in the match."""


class ShotsLanded(TypedDict):
    head: float
    """Damage from a headshot. In ``landed``, shots that hit the head."""
    body: int
    """Damage from a body shot. In ``landed``, shots that hit the body."""
    limbs: int
    """Shots that hit an arm or leg."""


class MatchWeapon(TypedDict):
    id: str
    """A unique ID that never changes."""
    kills: int
    shots: int
    """Shots fired."""
    hits: int
    """Shots that hit."""
    headshots: int
    """Hits that were headshots."""
    damage: int
    """Damage dealt. For a weapon, the damage of a single shot."""


class PlayerInMatch(TypedDict):
    id: str
    """A unique ID that never changes."""
    team: str | None
    """The team's colour. ``None`` in free-for-all."""
    result: Literal["win", "loss", "draw", "left"]
    """``win``, ``loss``, ``draw``, or ``left`` if they quit early."""
    place: int
    """Their position in the match or on the leaderboard."""
    kills: int
    deaths: int
    assists: int
    bestStreak: int
    """The most kills in a row without dying."""
    damage: int
    """Damage dealt. For a weapon, the damage of a single shot."""
    damageTaken: int
    """Damage received."""
    landed: ShotsLanded
    """How many shots hit each part of the body."""
    weapons: list[MatchWeapon]
    """One entry for each weapon."""


Kill = TypedDict(
    "Kill",
    {
        # Seconds since the match started.
        "seconds": float,
        # The player ID of the killer. None if their profile is hidden.
        "killer": str | None,
        # The player ID of the victim. None if their profile is hidden.
        "victim": str | None,
        # The weapon's ID.
        "weapon": str,
        # Whether the final shot was a headshot.
        "headshot": bool,
        # The distance between the two players, in game units.
        "distance": float,
        # past or present.
        "era": Literal["past", "present"],
        # The killer's position, as [x, y, z].
        "from": list[float],
        # The victim's position, as [x, y, z].
        "to": list[float],
        # The IDs of players who got an assist. Left out if nobody did.
        "assists": NotRequired[list[str]],
    },
)


class Duel(TypedDict):
    players: list[str]
    """The two players' IDs."""
    kills: list[int]
    """Each player's kills against the other."""


class WeaponUse(TypedDict):
    id: str
    """A unique ID that never changes."""
    useRate: float
    """The share of players who used it in a match, from 0 to 1."""
    killShare: float
    """The share of all kills made with it, from 0 to 1."""
    accuracy: float
    """The share of shots that hit, from 0 to 1."""
    headshotRate: float
    """The share of hits that were headshots, from 0 to 1."""
    damagePerMatch: float
    """Average damage dealt with it in a match."""
    killsPerMatch: float
    """Average kills with it in a match."""
    winRate: float
    """The share of matches won, from 0 to 1."""


class WeaponDay(TypedDict):
    date: str
    """The day, in UTC."""
    killShare: float
    """The share of all kills made with it, from 0 to 1."""
    accuracy: float
    """The share of shots that hit, from 0 to 1."""


class WeaponInMode(TypedDict):
    mode: str
    """The mode's ID."""
    killShare: float
    """The share of all kills made with it, from 0 to 1."""
    accuracy: float
    """The share of shots that hit, from 0 to 1."""


class WeaponOnMap(TypedDict):
    map: str
    """The map's ID."""
    killShare: float
    """The share of all kills made with it, from 0 to 1."""
    accuracy: float
    """The share of shots that hit, from 0 to 1."""


class WeaponTrend(TypedDict):
    id: str
    """A unique ID that never changes."""
    days: int
    """The number of days included."""
    daily: list[WeaponDay]
    """One entry for each day."""
    modes: list[WeaponInMode]
    """One entry for each mode, or the IDs of the modes available."""
    maps: list[WeaponOnMap]
    """One entry for each map."""


class MapUse(TypedDict):
    map: str
    """The map's ID."""
    playShare: float
    """The share of all matches, from 0 to 1."""
    averageMinutes: float
    """The average length of a match."""
    killsPerMinute: float
    """Average kills a minute, across the whole match."""
    topWeapon: str | None
    """The ID of the weapon with the most kills, or ``None``."""


class ModeUse(TypedDict):
    mode: str
    """The mode's ID."""
    playShare: float
    """The share of all matches, from 0 to 1."""
    averageMinutes: float
    """The average length of a match."""
    averagePlayers: float
    """The average number of players in a match."""
    killsPerMinute: float
    """Average kills a minute, across the whole match."""
    headshotRate: float
    """The share of hits that were headshots, from 0 to 1."""


class QueueTime(TypedDict):
    mode: str
    """The mode's ID."""
    region: Literal["eu", "us"]
    """``eu`` or ``us``."""
    medianSeconds: float
    """The median wait, in seconds."""
    p90Seconds: float
    """90% of searches take less time than this."""


class Weapon(TypedDict):
    id: str
    """A unique ID that never changes."""
    name: str
    """The name shown in the game."""
    slot: Literal["primary", "secondary"]
    """``primary`` or ``secondary``."""
    damage: int
    """Damage dealt. For a weapon, the damage of a single shot."""
    headshotMultiplier: float
    """How much a headshot multiplies damage by."""
    limbMultiplier: float
    """How much an arm or leg shot multiplies damage by."""
    fullDamageTo: int
    """The furthest distance that does full damage."""
    minDamageFrom: int
    """The distance where damage stops falling."""
    minDamage: int
    """The lowest damage a body shot can do at long range."""
    magazine: int
    """Shots in a full magazine."""
    roundsPerMinute: int
    """Rounds fired a minute."""
    reloadSeconds: float
    """Seconds to reload from empty."""
    pellets: NotRequired[int]
    """Pellets fired by each shot. Only shotguns have this."""


class Damage(TypedDict):
    id: str
    """A unique ID that never changes."""
    distance: float
    """The distance between the two players, in game units."""
    head: float
    """Damage from a headshot. In ``landed``, shots that hit the head."""
    body: int
    """Damage from a body shot. In ``landed``, shots that hit the body."""
    limb: float
    """Damage from a shot to the arm or leg."""


class Skin(TypedDict):
    id: str
    """A unique ID that never changes."""
    name: str
    """The name shown in the game."""
    weapon: str
    """The ID of the weapon it goes on."""


class Cosmetic(TypedDict):
    id: str
    """A unique ID that never changes."""
    name: str
    """The name shown in the game."""


class Cosmetics(TypedDict):
    skins: list[Skin]
    """Every weapon skin."""
    banners: list[Cosmetic]
    titles: list[Cosmetic]
    effects: list[Cosmetic]
    """Banner effects."""


class GameMap(TypedDict):
    id: str
    """A unique ID that never changes."""
    name: str
    """The name shown in the game."""
    modes: list[str]
    """One entry for each mode, or the IDs of the modes available."""


class Mode(TypedDict):
    id: str
    """A unique ID that never changes."""
    name: str
    """The name shown in the game."""
    teams: int
    """The number of teams, or 0 for free-for-all."""
    killLimit: int
    """The kills needed to win."""
    playersToStart: int
    """The fewest players needed to start."""


class StoreItem(TypedDict):
    id: str
    """A unique ID that never changes."""
    name: str
    """The name shown in the game."""
    type: str
    """The type of item."""
    price: int
    currency: Literal["chrons", "bytes"]
    """``chrons`` or ``bytes``."""
    until: str | None
    """When it leaves the store, in UTC, or ``None`` if there's no date set."""


class Reward(TypedDict):
    type: str
    """The type of item."""
    amount: NotRequired[int]
    """The quantity. Left out for items."""
    item: NotRequired[str]
    """The item's ID. Only on item rewards."""


class Tier(TypedDict):
    tier: int
    """The tier's number."""
    free: Reward | None
    """The reward on the free track, or ``None``."""
    premium: Reward | None
    """The reward on the premium track, or ``None``."""


class Season(TypedDict):
    name: str
    """The name shown in the game."""
    endsAt: str
    """When it ends, in UTC."""
    xpPerTier: int
    """The XP needed for each tier."""
    tiers: list[Tier]
    """Every tier, in order."""


class PatchNote(TypedDict):
    version: str
    """The version number."""
    title: str
    """The equipped title, or the title of a post."""
    type: str
    """The type of item."""
    publishedAt: str | None
    """When it was published, in UTC."""
    body: str
    """Damage from a body shot. In ``landed``, shots that hit the body."""


class OwnedItem(TypedDict):
    id: str
    """A unique ID that never changes."""
    name: str
    """The name shown in the game."""
    rarity: Literal["prototype", "enhanced", "specialist", "signature", "artisan"]
    """``prototype``, ``enhanced``, ``specialist``, ``signature`` or ``artisan``."""
    since: str
    """When they got it, in UTC."""


class Inventory(TypedDict):
    id: str
    """A unique ID that never changes."""
    skins: list[OwnedItem]
    """Weapon skins."""
    banners: list[OwnedItem]
    titles: list[OwnedItem]
    effects: list[OwnedItem]
    """Banner effects."""


class Loadout(TypedDict):
    name: str
    """The name the player gave it."""
    primary: str
    """The primary weapon's ID."""
    secondary: str | None
    """The secondary weapon's ID, or ``None``."""
    active: bool
    """Whether this loadout is equipped."""


class Loadouts(TypedDict):
    id: str
    """A unique ID that never changes."""
    loadouts: list[Loadout]
    """Their loadouts, in the same order as in the game."""
    skins: dict[str, str]
    """The skin equipped on each weapon, by weapon ID."""


class App(TypedDict):
    id: str
    """Your app's ID, which is also its client ID."""
    name: str
    """Your app's name."""
    plan: str
    """Your plan's ID."""
    permissions: list[str]
    """The key's permissions."""
    requestsThisMonth: int
    """Requests made this month by all of your apps."""
    requestsLeft: int
    """Requests left this month."""
    resetsAt: str
    """When your monthly limit resets, in UTC."""
