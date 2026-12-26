import { createHash, randomUUID } from "node:crypto"
import { createServer, type RequestListener, type ServerResponse } from "node:http"
import type { AddressInfo } from "node:net"
import examples from "./examples.json" with { type: "json" }

export interface Example {
  path: string
  resource: string
  method: string
  signedIn?: string
  args: string[]
  query: Record<string, string>
  list?: string
  paginated?: boolean
  body: any
}

interface RecordedRequest {
  method: string
  url: string
  token: string
  form: Record<string, string>
}

export const EXAMPLES = examples as Example[]
export const PLAYER_ID = "66bc9f21d4a07be3905c1e42"
const RATE_LIMIT_HEADERS = {
  "RateLimit-Limit": 60,
  "RateLimit-Remaining": 59,
  "RateLimit-Reset": 42,
  "X-Quota-Limit": 10000,
  "X-Quota-Remaining": 9990
}

type Response = (res: ServerResponse) => void

export function json(status: number, body: unknown, headers = {}): Response {
  return res => {
    res.writeHead(status, { "Content-Type": "application/json", ...headers })
    res.end(JSON.stringify(body))
  }
}

export function error(status: number, code: string, headers = {}, extra = {}): Response {
  return json(status, { error: { code, message: code, ...extra } }, headers)
}

const invalidGrant = json(400, { error: "invalid_grant", error_description: "Invalid code" })

export class MockServer {
  requests: RecordedRequest[] = []
  /** Responses to send before the default ones. */
  queue: Response[] = []
  expiresIn = 3600
  url = ""

  #codes = new Map<string, string>()
  #accessTokens = new Set<string>()
  #refreshTokens = new Map<string, { used: boolean }>()
  #server = createServer((req, res) => this.#handle(req, res))

  async start() {
    await new Promise<void>(resolve => this.#server.listen(0, "127.0.0.1", resolve))
    this.url = `http://127.0.0.1:${(this.#server.address() as AddressInfo).port}`
  }

  stop() {
    this.#server.closeAllConnections()
    this.#server.close()
  }

  reset() {
    this.requests = []
    this.queue = []
    this.expiresIn = 3600
  }

  approve(authorizeUrl: string) {
    const params = new URL(authorizeUrl).searchParams
    const code = `avc_${randomUUID()}`
    this.#codes.set(code, params.get("code_challenge")!)
    return { code, state: params.get("state")! }
  }

  #handle: RequestListener = async (req, res) => {
    let body = ""
    for await (const chunk of req) body += chunk
    const token = (req.headers.authorization ?? "").replace("Bearer ", "")
    const form = Object.fromEntries(new URLSearchParams(body))
    this.requests.push({ method: req.method!, url: req.url!, token, form })

    const { pathname } = new URL(req.url!, this.url)
    const respond = this.queue.shift() ?? this.#respond(pathname, token, form)
    respond(res)
  }

  #respond(path: string, token: string, form: Record<string, string>): Response {
    if (path.startsWith("/v1/oauth/")) return this.#oauth(path, form)
    if (token !== "avk_live_test" && !this.#accessTokens.has(token)) {
      return error(401, token.startsWith("avt_") ? "token_invalid" : "key_invalid")
    }
    const example = EXAMPLES.find(e => e.path === path)
    return example ? json(200, example.body, RATE_LIMIT_HEADERS) : error(404, "not_found")
  }

  #oauth(path: string, form: Record<string, string>): Response {
    if (form.client_id !== "app" || form.client_secret !== "secret") {
      return json(401, { error: "invalid_client", error_description: "Invalid client" })
    }
    if (path === "/v1/oauth/revoke") {
      this.#revokeAll()
      return json(200, {})
    }
    if (form.grant_type === "authorization_code") {
      const challenge = this.#codes.get(form.code!)
      const hash = createHash("sha256").update(form.code_verifier!).digest("base64url")
      this.#codes.delete(form.code!)
      return challenge === hash ? this.#issueTokens() : invalidGrant
    }
    const refreshToken = this.#refreshTokens.get(form.refresh_token!)
    if (!refreshToken) return invalidGrant
    if (refreshToken.used) {
      this.#revokeAll()
      return invalidGrant
    }
    refreshToken.used = true
    return this.#issueTokens()
  }

  #issueTokens(): Response {
    const accessToken = `avt_${randomUUID()}`
    const refreshToken = `avr_${randomUUID()}`
    this.#accessTokens.add(accessToken)
    this.#refreshTokens.set(refreshToken, { used: false })
    return json(200, {
      player_id: PLAYER_ID,
      access_token: accessToken,
      token_type: "Bearer",
      expires_in: this.expiresIn,
      refresh_token: refreshToken,
      scope: "identity inventory"
    })
  }

  #revokeAll() {
    this.#accessTokens.clear()
    this.#refreshTokens.clear()
  }
}
