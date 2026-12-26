import { AveroError } from "./error.js"
import { Paginator } from "./paginator.js"

export const VERSION = "0.1.0"
const MAX_RETRY_WAIT = 60
const MAX_CACHE_ENTRIES = 1000

export interface HttpOptions {
  /** Request timeout in milliseconds. Defaults to 10000. */
  timeout?: number
  /** Number of retries for rate limits, server errors and network errors. Defaults to 3. */
  retries?: number
  /** API base URL. Defaults to https://api.avero.gg */
  baseUrl?: string
}

export interface RateLimits {
  perMinute: number
  remainingThisMinute: number
  /** Seconds until the minute limit resets. */
  resetsIn: number
  perMonth: number
  remainingThisMonth: number
}

type Query = Record<string, string | number | undefined>

function parseError(status: number, text: string): AveroError {
  let body
  try {
    body = JSON.parse(text)
  } catch {}
  if (body?.error?.code) {
    return new AveroError(status, body.error.code, body.error.message, body.error.resetsAt)
  }
  if (body?.error_description) return new AveroError(status, body.error, body.error_description)
  if (status === 429) return new AveroError(status, "minute_limit", "Too many requests.")
  const code = status >= 500 ? "server_error" : "unexpected_response"
  return new AveroError(status, code, `The API returned status ${status}.`)
}

function connectionError(cause: unknown, timeout: number): AveroError {
  const { name } = cause as Error
  if (name === "TimeoutError") {
    return new AveroError(0, "timeout", `No response after ${timeout} ms.`, undefined, { cause })
  }
  const message =
    name === "SyntaxError" ? "The response wasn't valid JSON." : "Couldn't reach the API."
  return new AveroError(0, "network_error", message, undefined, { cause })
}

export function encodeId(id: string): string {
  if (typeof id !== "string" || !id.trim()) throw new TypeError("ID can't be empty")
  // A URL parser would treat these as "go up a level"
  if (/^\.{1,2}$/.test(id.trim())) throw new TypeError("Invalid ID")
  return encodeURIComponent(id.trim())
}

/** @internal */
export class HttpClient {
  readonly timeout: number
  readonly retries: number
  readonly baseUrl: string

  constructor({ timeout = 10_000, retries = 3, baseUrl = "https://api.avero.gg" }: HttpOptions) {
    this.timeout = timeout
    this.retries = retries
    const { protocol, hostname } = new URL(baseUrl)
    if (protocol !== "https:" && !["localhost", "127.0.0.1"].includes(hostname)) {
      throw new Error("baseUrl must use https")
    }
    this.baseUrl = baseUrl.replace(/\/+$/, "")
  }

  get(path: string, token: string) {
    return this.#send(path, { headers: { Authorization: `Bearer ${token}` } })
  }

  post(path: string, body: URLSearchParams) {
    return this.#send(path, { method: "POST", body })
  }

  async #send(path: string, init: RequestInit) {
    for (let attempt = 0; ; attempt++) {
      let error: AveroError
      let delay = 2 ** attempt
      try {
        const res = await fetch(this.baseUrl + path, {
          ...init,
          headers: { ...init.headers, "User-Agent": `avero-api-js/${VERSION}` },
          redirect: "error",
          signal: AbortSignal.timeout(this.timeout)
        })
        const text = await res.text()
        if (res.ok) {
          JSON.parse(text)
          return { text, headers: res.headers }
        }
        error = parseError(res.status, text)
        delay = Number(res.headers.get("Retry-After")) || delay
      } catch (cause) {
        error = connectionError(cause, this.timeout)
      }

      // Codes and refresh tokens are single use, so a POST is only retried if it was rate limited
      const retryable =
        error.code === "minute_limit" ||
        (init.method !== "POST" && (error.status === 0 || error.status >= 500))
      if (!retryable || attempt >= this.retries || delay > MAX_RETRY_WAIT) throw error
      await new Promise(resolve => setTimeout(resolve, delay * 1000))
    }
  }
}

/** @internal */
export class ApiClient {
  rateLimits: RateLimits | null = null
  readonly #cache = new Map<string, { expires: number; text: Promise<string> }>()

  constructor(
    readonly http: HttpClient,
    readonly token: () => string | Promise<string>,
    readonly cacheEnabled = false
  ) {}

  async get<T>(path: string, query: Query = {}, ttl = 0): Promise<T> {
    const params = new URLSearchParams()
    for (const [key, value] of Object.entries(query)) {
      if (value !== undefined) params.set(key, String(value))
    }
    const url = params.size ? `${path}?${params}` : path
    return JSON.parse(await (this.cacheEnabled && ttl ? this.#cached(url, ttl) : this.#fetch(url)))
  }

  async list<T>(path: string, key: string, query: Query = {}, ttl = 0): Promise<T[]> {
    const body = await this.get<Record<string, T[]>>(path, query, ttl)
    return body[key]!
  }

  paginate<T>(path: string, key: string, query: Query = {}, ttl = 0): Paginator<T> {
    return new Paginator<T>(async page => {
      const body = await this.get<any>(path, { ...query, page }, ttl)
      return { page: body.page, totalPages: body.totalPages, items: body[key] }
    })
  }

  #cached(url: string, ttl: number): Promise<string> {
    const hit = this.#cache.get(url)
    if (hit && hit.expires > Date.now()) return hit.text

    const text = this.#fetch(url)
    this.#cache.delete(url)
    this.#cache.set(url, { expires: Date.now() + ttl * 1000, text })
    if (this.#cache.size > MAX_CACHE_ENTRIES) {
      this.#cache.delete(this.#cache.keys().next().value!)
    }
    text.catch(() => this.#cache.delete(url))
    return text
  }

  async #fetch(url: string): Promise<string> {
    const { text, headers } = await this.http.get(url, await this.token())
    if (headers.has("RateLimit-Limit")) {
      this.rateLimits = {
        perMinute: Number(headers.get("RateLimit-Limit")),
        remainingThisMinute: Number(headers.get("RateLimit-Remaining")),
        resetsIn: Number(headers.get("RateLimit-Reset")),
        perMonth: Number(headers.get("X-Quota-Limit")),
        remainingThisMonth: Number(headers.get("X-Quota-Remaining"))
      }
    }
    return text
  }
}
