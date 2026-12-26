# Generated from the API reference. Do not edit.
from __future__ import annotations

from typing import Literal

from .._utils import encode_id
from ..types import (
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
    WeaponUse,
)
from .http import AsyncApiClient
from .paginator import AsyncPaginator


class AsyncPlayers:
    def __init__(self, api: AsyncApiClient) -> None:
        self._api = api

    async def find(self, name: str) -> list[PlayerName]:
        """Search for players by username.

        Returns up to 10 players whose username starts with ``name``, in alphabetical order.
        Capital letters don't matter, and hidden profiles aren't included.
        Save the ID when you get it, because usernames can change.
        """
        return await self._api.get_list("/v1/u", "players", {"name": name}, ttl=60)

    async def get(self, player_id: str) -> Player:
        """A player's names, level, banner, title and leaderboard places.

        ``places`` has an entry for each leaderboard where the player is in the top 100. It's
        empty if there aren't any.
        """
        return await self._api.get(f"/v1/u/{encode_id(player_id)}", ttl=60)

    async def stats(self, player_id: str) -> PlayerStats:
        """A player's wins, K/D, accuracy, headshots and hours played.

        Covers every match the player has finished, and updates at the end of each one.
        """
        return await self._api.get(f"/v1/u/{encode_id(player_id)}/stats", ttl=60)

    async def weapons(self, player_id: str) -> list[PlayerWeapon]:
        """A player's stats with each weapon.

        Sorted by kills, highest first. Weapons the player has never fired are left out.
        """
        return await self._api.get_list(f"/v1/u/{encode_id(player_id)}/weapons", "weapons", ttl=60)

    async def career(self, player_id: str) -> Career:
        """A player's best results in a single match, and their record on each mode and map.

        Best results are from the last year. The best ``accuracy`` only counts matches where they
        fired at least 25 shots.
        """
        return await self._api.get(f"/v1/u/{encode_id(player_id)}/career", ttl=60)

    async def form(self, player_id: str) -> Form:
        """A player's stats for this week, and their last 20 results.

        The week starts on Monday at 00:00 UTC. The newest result is first in ``recent``.
        """
        return await self._api.get(f"/v1/u/{encode_id(player_id)}/form", ttl=60)

    async def leaderboard(
        self,
        board: Literal["wins", "kills", "level"],
        *,
        period: Literal["week", "all"] | None = None,
    ) -> list[LeaderboardEntry]:
        """The top 100 players by wins, kills or level.

        Updated every five minutes. If a player on the board has a hidden profile, their place is
        skipped.

        Args:
            board: ``wins``, ``kills`` or ``level``.
            period: ``week`` for this week or ``all`` for all time. The default is ``all``.
        """
        return await self._api.get_list(
            f"/v1/leaderboards/{encode_id(board)}", "entries", {"period": period}, ttl=300
        )

    def matches(
        self, player_id: str, *, mode: str | None = None, map: str | None = None
    ) -> AsyncPaginator[PlayerMatch]:
        """A player's matches from the last year.

        Newest first, with 20 to a page. Use a match's ``id`` to get its full scoreboard.

        Args:
            player_id: The player's ID.
            mode: Only include this mode, for example ``3v3v3`` or ``ffa``.
            map: Only include this map. Takes an ID from ``/v1/maps``.
        """
        return self._api.paginate(
            f"/v1/u/{encode_id(player_id)}/matches", "matches", {"mode": mode, "map": map}, ttl=60
        )


class AsyncMatches:
    def __init__(self, api: AsyncApiClient) -> None:
        self._api = api

    async def get(self, match_id: str) -> Match:
        """The full scoreboard for a match.

        Players are listed in the order they finished. A player with a hidden profile has
        ``hidden`` set to ``True``, and no ID or names.
        """
        return await self._api.get(f"/v1/matches/{encode_id(match_id)}", ttl=86400)

    async def player(self, match_id: str, player_id: str) -> PlayerInMatch:
        """One player's result in a match, broken down by weapon.

        Includes where their shots landed and how much damage they took.
        """
        return await self._api.get(
            f"/v1/matches/{encode_id(match_id)}/u/{encode_id(player_id)}", ttl=86400
        )

    async def kills(
        self, match_id: str, *, player: str | None = None, weapon: str | None = None
    ) -> list[Kill]:
        """Every kill in a match, in order, with its position.

        ``from`` is where the killer was and ``to`` is where the victim was, as ``[x, y, z]``. The
        y axis points up.
        ``era`` is ``past`` or ``present``. The map has a different layout in each.

        Args:
            match_id: The match's ID.
            player: Only include this player's kills and deaths. Takes a player ID.
            weapon: Only include kills with this weapon. Takes a weapon ID.
        """
        return await self._api.get_list(
            f"/v1/matches/{encode_id(match_id)}/kills",
            "kills",
            {"player": player, "weapon": weapon},
            ttl=86400,
        )

    async def duels(self, match_id: str) -> list[Duel]:
        """How many times each pair of players killed each other.

        The two numbers in ``kills`` are in the same order as ``players``. Pairs with no kills
        between them are left out.
        """
        return await self._api.get_list(
            f"/v1/matches/{encode_id(match_id)}/duels", "duels", ttl=86400
        )


class AsyncStats:
    def __init__(self, api: AsyncApiClient) -> None:
        self._api = api

    async def weapons(
        self,
        *,
        days: Literal[7, 30, 90] | None = None,
        mode: str | None = None,
        map: str | None = None,
    ) -> list[WeaponUse]:
        """Usage, accuracy and win rate for each weapon.

        Args:
            days: How many days to include: ``7``, ``30`` or ``90``. The default is ``30``.
            mode: Only include this mode, for example ``3v3v3`` or ``ffa``.
            map: Only include this map. Takes an ID from ``/v1/maps``.
        """
        return await self._api.get_list(
            "/v1/stats/weapons", "weapons", {"days": days, "mode": mode, "map": map}, ttl=3600
        )

    async def weapon(
        self, weapon_id: str, *, days: Literal[7, 30, 90] | None = None
    ) -> WeaponTrend:
        """One weapon's stats by day, mode and map.

        Args:
            weapon_id: The weapon's ID, from ``/v1/weapons``.
            days: How many days to include: ``7``, ``30`` or ``90``. The default is ``30``.
        """
        return await self._api.get(
            f"/v1/stats/weapons/{encode_id(weapon_id)}", {"days": days}, ttl=3600
        )

    async def maps(
        self, *, days: Literal[7, 30, 90] | None = None, mode: str | None = None
    ) -> list[MapUse]:
        """Play rate, match length and top weapon for each map.

        Args:
            days: How many days to include: ``7``, ``30`` or ``90``. The default is ``30``.
            mode: Only include this mode, for example ``3v3v3`` or ``ffa``.
        """
        return await self._api.get_list(
            "/v1/stats/maps", "maps", {"days": days, "mode": mode}, ttl=3600
        )

    async def modes(
        self, *, days: Literal[7, 30, 90] | None = None, map: str | None = None
    ) -> list[ModeUse]:
        """Play rate, match length and player count for each mode.

        Args:
            days: How many days to include: ``7``, ``30`` or ``90``. The default is ``30``.
            map: Only include this map. Takes an ID from ``/v1/maps``.
        """
        return await self._api.get_list(
            "/v1/stats/modes", "modes", {"days": days, "map": map}, ttl=3600
        )

    async def queue(
        self,
        *,
        days: Literal[7, 30, 90] | None = None,
        mode: str | None = None,
        region: Literal["eu", "us"] | None = None,
    ) -> list[QueueTime]:
        """How long players wait for a match.

        Half of searches finish within ``medianSeconds``, and 90% finish within ``p90Seconds``.

        Args:
            days: How many days to include: ``7``, ``30`` or ``90``. The default is ``30``.
            mode: Only include this mode, for example ``3v3v3`` or ``ffa``.
            region: Only include this region, ``eu`` or ``us``.
        """
        return await self._api.get_list(
            "/v1/stats/queue", "queues", {"days": days, "mode": mode, "region": region}, ttl=3600
        )


class AsyncGame:
    def __init__(self, api: AsyncApiClient) -> None:
        self._api = api

    async def weapons(self) -> list[Weapon]:
        """Every weapon, with its damage, range, fire rate and reload time.

        These are the values the game is using at the moment. They update as soon as a weapon is
        changed.
        """
        return await self._api.get_list("/v1/weapons", "weapons", ttl=3600)

    async def weapon(self, weapon_id: str) -> Weapon:
        """One weapon's damage, range, fire rate and reload time."""
        return await self._api.get(f"/v1/weapons/{encode_id(weapon_id)}", ttl=3600)

    async def damage(self, weapon_id: str, *, distance: float | None = None) -> Damage:
        """The damage a weapon does at a given distance.

        Calculated in the same way as the game. For shotguns, it's the damage of a single pellet.

        Args:
            weapon_id: The weapon's ID.
            distance: How far away the target is, from 0 to 1000.
        """
        return await self._api.get(
            f"/v1/weapons/{encode_id(weapon_id)}/damage", {"distance": distance}, ttl=3600
        )

    async def cosmetics(self) -> Cosmetics:
        """Every weapon skin, banner and title."""
        return await self._api.get("/v1/cosmetics", ttl=3600)

    async def maps(self) -> list[GameMap]:
        """Every map, and the modes you can play on it."""
        return await self._api.get_list("/v1/maps", "maps", ttl=3600)

    async def modes(self) -> list[Mode]:
        """Every mode, with its teams, kill limit and minimum players."""
        return await self._api.get_list("/v1/modes", "modes", ttl=3600)

    async def shop(self) -> list[StoreItem]:
        """Everything in the store at the moment."""
        return await self._api.get_list("/v1/shop", "items", ttl=300)

    async def season(self) -> Season:
        """The current season and its battle pass rewards.

        Returns a ``404`` when there isn't a season running.
        """
        return await self._api.get("/v1/season", ttl=3600)

    def patch_notes(self) -> AsyncPaginator[PatchNote]:
        """The patch notes for each update, newest first."""
        return self._api.paginate("/v1/patch-notes", "patchNotes", ttl=3600)


class AsyncPlayerResource:
    def __init__(self, api: AsyncApiClient, id: str) -> None:
        self._api = api
        self.id = id

    async def profile(self) -> Player:
        """A player's names, level, banner, title and leaderboard places.

        ``places`` has an entry for each leaderboard where the player is in the top 100. It's
        empty if there aren't any.
        """
        return await self._api.get(f"/v1/u/{encode_id(self.id)}")

    async def stats(self) -> PlayerStats:
        """A player's wins, K/D, accuracy, headshots and hours played.

        Covers every match the player has finished, and updates at the end of each one.
        """
        return await self._api.get(f"/v1/u/{encode_id(self.id)}/stats")

    async def weapons(self) -> list[PlayerWeapon]:
        """A player's stats with each weapon.

        Sorted by kills, highest first. Weapons the player has never fired are left out.
        """
        return await self._api.get_list(f"/v1/u/{encode_id(self.id)}/weapons", "weapons")

    async def career(self) -> Career:
        """A player's best results in a single match, and their record on each mode and map.

        Best results are from the last year. The best ``accuracy`` only counts matches where they
        fired at least 25 shots.
        """
        return await self._api.get(f"/v1/u/{encode_id(self.id)}/career")

    async def form(self) -> Form:
        """A player's stats for this week, and their last 20 results.

        The week starts on Monday at 00:00 UTC. The newest result is first in ``recent``.
        """
        return await self._api.get(f"/v1/u/{encode_id(self.id)}/form")

    async def inventory(self) -> Inventory:
        """The skins, banners and titles a player owns.

        ``id`` has to match the OAuth token. It's the ``player_id`` from the token response.
        """
        return await self._api.get(f"/v1/u/{encode_id(self.id)}/inventory")

    async def loadouts(self) -> Loadouts:
        """A player's loadouts, and the skins equipped on their weapons."""
        return await self._api.get(f"/v1/u/{encode_id(self.id)}/loadouts")
