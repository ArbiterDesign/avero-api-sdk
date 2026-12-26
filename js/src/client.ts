import { assertServer, env } from "./env.js"
import { ApiClient, HttpClient, type HttpOptions, type RateLimits } from "./http.js"
import { Game, Matches, Players, Stats } from "./resources.js"
import type { App } from "./types.js"

export interface AveroOptions extends HttpOptions {
  /** Cache responses in memory. Defaults to false. */
  cache?: boolean
}

/**
 * Avero API client.
 *
 * @example
 * const avero = new Avero()
 * const [player] = await avero.players.find("sage")
 * const stats = await avero.players.stats(player.id)
 */
export class Avero {
  readonly players: Players
  readonly matches: Matches
  readonly stats: Stats
  readonly game: Game
  readonly #api: ApiClient

  /** @param key API key. Defaults to the `AVERO_KEY` environment variable. */
  constructor(key = env("AVERO_KEY"), options: AveroOptions = {}) {
    assertServer("API key")
    const token = key?.trim()
    if (!token) throw new Error("Missing API key. Set AVERO_KEY or pass it to new Avero()")

    this.#api = new ApiClient(new HttpClient(options), () => token, options.cache)
    this.players = new Players(this.#api)
    this.matches = new Matches(this.#api)
    this.stats = new Stats(this.#api)
    this.game = new Game(this.#api)
  }

  /** Get your app, plan and remaining requests. */
  app(): Promise<App> {
    return this.#api.get("/v1/app")
  }

  /** Rate limits from the last response, or null before the first request. */
  get rateLimits(): RateLimits | null {
    return this.#api.rateLimits
  }
}
