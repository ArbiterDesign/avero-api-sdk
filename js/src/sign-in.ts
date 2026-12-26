import { assertServer, env } from "./env.js"
import { AveroError } from "./error.js"
import { ApiClient, HttpClient, type HttpOptions } from "./http.js"
import { PlayerResource } from "./resources.js"

const REFRESH_CACHE_SECONDS = 60

export type Scope = "identity" | "inventory" | "loadouts"

export interface Tokens {
  playerId: string
  accessToken: string
  /** Single use. Each refresh returns a new one. */
  refreshToken: string
  /** Unix timestamp in seconds. */
  expiresAt: number
  scopes: Scope[]
}

export interface PendingSignIn {
  state: string
  verifier: string
}

export interface SignInOptions extends HttpOptions {
  /** Defaults to the `AVERO_CLIENT_ID` environment variable. */
  clientId?: string
  /** Defaults to the `AVERO_CLIENT_SECRET` environment variable. */
  clientSecret?: string
  /** Must match one of your app's redirect URLs exactly. */
  redirectUrl: string
  /** Defaults to `["identity"]`. */
  scopes?: Scope[]
  /** Defaults to https://developers.avero.gg/authorize */
  authorizeUrl?: string
}

export type SaveTokens = (tokens: Tokens) => unknown
export type CallbackParams = string | URL | URLSearchParams | Record<string, unknown>

const now = () => Math.floor(Date.now() / 1000)

function base64url(bytes: Uint8Array): string {
  return btoa(String.fromCharCode(...bytes))
    .replaceAll("+", "-")
    .replaceAll("/", "_")
    .replace(/=+$/, "")
}

function randomString(): string {
  return base64url(crypto.getRandomValues(new Uint8Array(32)))
}

function parseParams(params: CallbackParams): Record<string, unknown> {
  if (typeof params === "string") params = new URL(params, "http://localhost")
  if (params instanceof URL) params = params.searchParams
  return params instanceof URLSearchParams ? Object.fromEntries(params) : params
}

/** Sign in with Avero (OAuth 2.0 with PKCE). */
export class SignIn {
  readonly #http: HttpClient
  readonly #clientId: string
  readonly #clientSecret: string
  readonly #redirectUrl: string
  readonly #scopes: Scope[]
  readonly #authorizeUrl: string
  readonly #refreshes = new Map<string, { startedAt: number; tokens: Promise<Tokens> }>()

  constructor(options: SignInOptions) {
    assertServer("client secret")
    const clientId = options.clientId ?? env("AVERO_CLIENT_ID")
    const clientSecret = options.clientSecret ?? env("AVERO_CLIENT_SECRET")
    if (!clientId || !clientSecret) {
      throw new Error("Missing client ID or secret. Set AVERO_CLIENT_ID and AVERO_CLIENT_SECRET")
    }
    this.#http = new HttpClient(options)
    this.#clientId = clientId.trim()
    this.#clientSecret = clientSecret.trim()
    this.#redirectUrl = options.redirectUrl
    this.#scopes = options.scopes ?? ["identity"]
    this.#authorizeUrl = options.authorizeUrl ?? "https://developers.avero.gg/authorize"
  }

  /** Create an authorization URL. Store `pending` in the user's session for `finish()`. */
  async start(): Promise<{ url: string; pending: PendingSignIn }> {
    const pending = { state: randomString(), verifier: randomString() }
    const hash = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(pending.verifier))
    const params = new URLSearchParams({
      client_id: this.#clientId,
      redirect_uri: this.#redirectUrl,
      response_type: "code",
      scope: this.#scopes.join(" "),
      state: pending.state,
      code_challenge: base64url(new Uint8Array(hash)),
      code_challenge_method: "S256"
    })
    return { url: `${this.#authorizeUrl}?${params}`, pending }
  }

  /**
   * Exchange the callback's code for tokens.
   *
   * @param params The callback URL or its query parameters.
   * @param pending The value from `start()`.
   * @throws {AveroError} `access_denied` if the player cancelled, `state_mismatch` if the state is wrong.
   */
  async finish(params: CallbackParams, pending?: PendingSignIn | null): Promise<Tokens> {
    const { state, code, error } = parseParams(params)
    if (!pending?.state || state !== pending.state) {
      throw new AveroError(0, "state_mismatch", "The state doesn't match this session.")
    }
    if (error) throw new AveroError(0, String(error), `Sign-in failed: ${error}`)
    return this.#requestTokens({
      grant_type: "authorization_code",
      code: String(code),
      redirect_uri: this.#redirectUrl,
      code_verifier: pending.verifier
    })
  }

  /**
   * Create a client for a signed-in player. The access token is refreshed when it expires.
   *
   * @param save Called with the new tokens after each refresh.
   */
  player(tokens: Tokens, save?: SaveTokens): SignedInPlayer {
    return new SignedInPlayer(this, this.#http, tokens, save)
  }

  /** Get a new pair of tokens. `player()` does this automatically. */
  refresh(refreshToken: string): Promise<Tokens> {
    for (const [token, { startedAt }] of this.#refreshes) {
      if (startedAt < now() - REFRESH_CACHE_SECONDS) this.#refreshes.delete(token)
    }
    // Using a refresh token twice revokes the player's tokens, so concurrent calls share one request
    const existing = this.#refreshes.get(refreshToken)
    if (existing) return existing.tokens

    const tokens = this.#requestTokens({ grant_type: "refresh_token", refresh_token: refreshToken })
    this.#refreshes.set(refreshToken, { startedAt: now(), tokens })
    tokens.catch(() => this.#refreshes.delete(refreshToken))
    return tokens
  }

  /** Revoke all of your app's tokens for a player, given either of their tokens. */
  async revoke(token: string): Promise<void> {
    await this.#post("/v1/oauth/revoke", { token })
  }

  async #requestTokens(params: Record<string, string>): Promise<Tokens> {
    const body = await this.#post("/v1/oauth/token", params)
    return {
      playerId: body.player_id,
      accessToken: body.access_token,
      refreshToken: body.refresh_token,
      expiresAt: now() + body.expires_in,
      scopes: body.scope.split(" ")
    }
  }

  async #post(path: string, params: Record<string, string>) {
    const credentials = { client_id: this.#clientId, client_secret: this.#clientSecret }
    const { text } = await this.#http.post(path, new URLSearchParams({ ...params, ...credentials }))
    return JSON.parse(text)
  }
}

export class SignedInPlayer extends PlayerResource {
  readonly #signIn: SignIn
  readonly #save?: SaveTokens
  #tokens: Tokens

  /** @internal */
  constructor(signIn: SignIn, http: HttpClient, tokens: Tokens, save?: SaveTokens) {
    super(new ApiClient(http, () => this.#accessToken()), tokens.playerId)
    this.#signIn = signIn
    this.#save = save
    this.#tokens = tokens
  }

  get tokens(): Tokens {
    return this.#tokens
  }

  /** Revoke the player's tokens. */
  async signOut(): Promise<void> {
    await this.#signIn.revoke(this.#tokens.refreshToken)
  }

  async #accessToken(): Promise<string> {
    const current = this.#tokens
    if (current.expiresAt - 60 > now()) return current.accessToken

    let tokens: Tokens
    try {
      tokens = await this.#signIn.refresh(current.refreshToken)
    } catch (cause) {
      if (!(cause instanceof AveroError) || cause.code !== "invalid_grant") throw cause
      const message = "The player needs to sign in again."
      throw new AveroError(401, "token_invalid", message, undefined, { cause })
    }
    if (this.#tokens === current) {
      this.#tokens = tokens
      await this.#save?.(tokens)
    }
    return tokens.accessToken
  }
}
