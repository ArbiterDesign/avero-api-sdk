import { inspect } from "node:util"
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from "vitest"
import { Avero, AveroError, type AveroOptions } from "../src/index.js"
import { error, EXAMPLES, json, MockServer, PLAYER_ID } from "./server.js"

const server = new MockServer()
beforeAll(() => server.start())
afterAll(() => server.stop())
beforeEach(() => server.reset())

function createClient(options: AveroOptions = {}) {
  return new Avero("avk_live_test", { baseUrl: server.url, ...options })
}

describe("endpoints", () => {
  const examples = EXAMPLES.filter(e => e.method && e.resource !== "app")

  it.each(examples)("$resource.$method", async ({ resource, method, args, path, query, ...e }) => {
    const client: any = createClient()
    const result = await client[resource][method](...args)
    if (e.paginated) {
      expect((await result.page()).items).toEqual(e.body[e.list!])
      return
    }
    const params = new URLSearchParams(query)
    expect(result).toEqual(e.list ? e.body[e.list] : e.body)
    expect(server.requests).toEqual([
      {
        method: "GET",
        url: params.size ? `${path}?${params}` : path,
        token: "avk_live_test",
        form: {}
      }
    ])
  })

  it("app", async () => {
    const example = EXAMPLES.find(e => e.path === "/v1/app")!
    expect(await createClient().app()).toEqual(example.body)
  })

  it("omits undefined options", async () => {
    await createClient().stats.weapons({ days: 7, mode: "ffa", map: undefined })
    expect(server.requests[0]!.url).toBe("/v1/stats/weapons?days=7&mode=ffa")
  })

  it("encodes IDs", async () => {
    await expect(createClient().players.get("../app?x=1")).rejects.toThrow("not_found")
    expect(server.requests[0]!.url).toBe("/v1/u/..%2Fapp%3Fx%3D1")
  })

  it("rejects empty IDs", () => {
    expect(() => createClient().players.get(" ")).toThrow("ID can't be empty")
  })

  it("rejects dot segments", () => {
    expect(() => createClient().players.get("..")).toThrow("Invalid ID")
    expect(() => createClient().game.weapon(".")).toThrow("Invalid ID")
  })
})

describe("errors", () => {
  it("waits for Retry-After when rate limited", async () => {
    server.queue.push(error(429, "minute_limit", { "Retry-After": "1" }))
    const start = Date.now()
    await createClient().app()
    expect(Date.now() - start).toBeGreaterThan(950)
    expect(server.requests).toHaveLength(2)
  })

  it.each([
    ["server errors", error(500, "server_error")],
    ["non-JSON errors", res => res.writeHead(502).end("<html>")],
    ["truncated responses", res => res.writeHead(200).end('{"id":"lock')]
  ] as [string, (typeof server.queue)[0]][])("retries %s", async (_, response) => {
    server.queue.push(response)
    await createClient().app()
    expect(server.requests).toHaveLength(2)
  })

  it("throws after the last retry", async () => {
    server.queue.push(error(500, "server_error"), error(500, "server_error"))
    const promise = createClient({ retries: 1 }).app()
    await expect(promise).rejects.toMatchObject({ status: 500, code: "server_error" })
    expect(server.requests).toHaveLength(2)
  })

  it("doesn't retry other errors", async () => {
    const promise = createClient().players.get("unknown")
    await expect(promise).rejects.toThrow(AveroError)
    await expect(promise).rejects.toMatchObject({ status: 404, code: "not_found" })
    expect(server.requests).toHaveLength(1)
  })

  it("doesn't retry the monthly limit", async () => {
    server.queue.push(error(429, "month_limit", {}, { resetsAt: "2027-01-01T00:00:00.000Z" }))
    await expect(createClient().app()).rejects.toMatchObject({
      code: "month_limit",
      resetsAt: "2027-01-01T00:00:00.000Z"
    })
    expect(server.requests).toHaveLength(1)
  })

  it("doesn't wait longer than a minute", async () => {
    server.queue.push(error(429, "minute_limit", { "Retry-After": "3600" }))
    await expect(createClient().app()).rejects.toMatchObject({ code: "minute_limit" })
  })

  it("times out", async () => {
    server.queue.push(() => {})
    const promise = createClient({ timeout: 100, retries: 0 }).app()
    await expect(promise).rejects.toMatchObject({ status: 0, code: "timeout" })
  })

  it("handles connection errors", async () => {
    const promise = createClient({ baseUrl: "http://127.0.0.1:1", retries: 0 }).app()
    await expect(promise).rejects.toMatchObject({ status: 0, code: "network_error" })
  })
})

describe("cache", () => {
  it("is off by default", async () => {
    const client = createClient()
    await client.game.maps()
    await client.game.maps()
    expect(server.requests).toHaveLength(2)
  })

  it("reuses responses", async () => {
    const client = createClient({ cache: true })
    const [first, second] = await Promise.all([client.game.maps(), client.game.maps()])
    first[0]!.name = "changed"
    expect(second[0]!.name).toBe("Crucible")
    expect((await client.game.maps())[0]!.name).toBe("Crucible")
    expect(server.requests).toHaveLength(1)
  })

  it("doesn't cache app()", async () => {
    const client = createClient({ cache: true })
    await client.app()
    await client.app()
    expect(server.requests).toHaveLength(2)
  })

  it("doesn't cache errors", async () => {
    const client = createClient({ cache: true, retries: 0 })
    server.queue.push(error(500, "server_error"))
    await expect(client.game.maps()).rejects.toThrow()
    expect(await client.game.maps()).toHaveLength(1)
  })
})

describe("pagination", () => {
  function matches(page: number, ids: string[]) {
    return json(200, { page, totalPages: 3, matches: ids.map(id => ({ id })) })
  }

  it("iterates over every page and skips repeated matches", async () => {
    server.queue.push(matches(1, ["f", "e"]), matches(2, ["e", "d"]), matches(3, ["c"]))
    const ids = []
    for await (const match of createClient().players.matches(PLAYER_ID, { mode: "ffa" })) {
      ids.push(match.id)
    }
    expect(ids).toEqual(["f", "e", "d", "c"])
    expect(server.requests.map(r => r.url)).toEqual(
      [1, 2, 3].map(page => `/v1/u/${PLAYER_ID}/matches?mode=ffa&page=${page}`)
    )
  })

  it("take() stops when it has enough items", async () => {
    server.queue.push(matches(1, ["f", "e"]), matches(2, ["d", "c"]))
    const paginator = createClient().players.matches(PLAYER_ID)
    expect(await paginator.take(3)).toHaveLength(3)
    expect(await paginator.take(0)).toEqual([])
    expect(server.requests).toHaveLength(2)
  })
})

describe("API key", () => {
  it("defaults to AVERO_KEY", async () => {
    vi.stubEnv("AVERO_KEY", "avk_live_test\n")
    await new Avero(undefined, { baseUrl: server.url }).app()
    expect(server.requests[0]!.token).toBe("avk_live_test")
    vi.unstubAllEnvs()
  })

  it("is required", () => {
    expect(() => new Avero("")).toThrow("Missing API key")
  })

  it("isn't logged with the client", () => {
    const client = createClient()
    const output = inspect(client, { depth: 10, showHidden: true }) + JSON.stringify(client)
    expect(output).not.toContain("avk_live_test")
  })

  it("isn't sent without https", () => {
    expect(() => createClient({ baseUrl: "http://api.example.com" })).toThrow("must use https")
  })

  it("can't be used in a browser", () => {
    vi.stubGlobal("document", {})
    expect(() => createClient()).toThrow("Call the API from your server")
    vi.unstubAllGlobals()
  })
})

it("exposes rate limits", async () => {
  const client = createClient()
  expect(client.rateLimits).toBeNull()
  await client.app()
  expect(client.rateLimits).toEqual({
    perMinute: 60,
    remainingThisMinute: 59,
    resetsIn: 42,
    perMonth: 10000,
    remainingThisMonth: 9990
  })
})
