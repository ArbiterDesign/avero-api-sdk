import { inspect } from "node:util"
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from "vitest"
import { SignIn, type SignInOptions } from "../src/index.js"
import { error, EXAMPLES, json, MockServer, PLAYER_ID } from "./server.js"

const REDIRECT_URL = "http://localhost:3000/callback"

const server = new MockServer()
beforeAll(() => server.start())
afterAll(() => server.stop())
beforeEach(() => server.reset())

function createSignIn(options: Partial<SignInOptions> = {}) {
  return new SignIn({
    clientId: "app",
    clientSecret: "secret",
    redirectUrl: REDIRECT_URL,
    scopes: ["identity", "inventory"],
    baseUrl: server.url,
    ...options
  })
}

async function getTokens(signIn: SignIn) {
  const { url, pending } = await signIn.start()
  return signIn.finish(server.approve(url), pending)
}

describe("start", () => {
  it("creates an authorization URL", async () => {
    const { url, pending } = await createSignIn().start()
    const { origin, pathname, searchParams } = new URL(url)
    expect(origin + pathname).toBe("https://developers.avero.gg/authorize")
    expect(Object.fromEntries(searchParams)).toEqual({
      client_id: "app",
      redirect_uri: REDIRECT_URL,
      response_type: "code",
      scope: "identity inventory",
      state: pending.state,
      code_challenge: expect.stringMatching(/^[\w-]{43}$/),
      code_challenge_method: "S256"
    })
  })

  it("requires a client ID and secret", () => {
    expect(() => createSignIn({ clientSecret: "" })).toThrow("Missing client ID or secret")
  })
})

describe("finish", () => {
  it.each([
    ["query object", (query: Record<string, string>) => query],
    ["URLSearchParams", (query: Record<string, string>) => new URLSearchParams(query)],
    [
      "URL",
      (query: Record<string, string>) => new URL(`${REDIRECT_URL}?${new URLSearchParams(query)}`)
    ],
    ["relative URL", (query: Record<string, string>) => `/callback?${new URLSearchParams(query)}`]
  ])("accepts a %s", async (_, convert) => {
    const signIn = createSignIn()
    const { url, pending } = await signIn.start()
    const tokens = await signIn.finish(convert(server.approve(url)), pending)
    expect(tokens).toMatchObject({ playerId: PLAYER_ID, scopes: ["identity", "inventory"] })
    expect(tokens.expiresAt - Date.now() / 1000).toBeCloseTo(3600, -1)
    expect(server.requests[0]!.form.redirect_uri).toBe(REDIRECT_URL)
  })

  it("checks the state", async () => {
    const signIn = createSignIn()
    const { url, pending } = await signIn.start()
    const query = server.approve(url)
    const expected = { code: "state_mismatch" }
    await expect(signIn.finish({ ...query, state: "x" }, pending)).rejects.toMatchObject(expected)
    await expect(signIn.finish({ code: "x" }, pending)).rejects.toMatchObject(expected)
    await expect(signIn.finish({ code: "x" }, {} as any)).rejects.toMatchObject(expected)
    await expect(signIn.finish(query, undefined)).rejects.toMatchObject(expected)
    expect(server.requests).toHaveLength(0)
  })

  it("throws if the player cancelled", async () => {
    const signIn = createSignIn()
    const { pending } = await signIn.start()
    const promise = signIn.finish({ error: "access_denied", state: pending.state }, pending)
    await expect(promise).rejects.toMatchObject({ code: "access_denied" })
  })
})

describe("player", () => {
  it("fetches the player's data", async () => {
    const signIn = createSignIn()
    const player: any = signIn.player(await getTokens(signIn))
    expect(player.id).toBe(PLAYER_ID)
    for (const { signedIn, list, body } of EXAMPLES.filter(e => e.signedIn)) {
      expect(await player[signedIn!]()).toEqual(list ? body[list] : body)
    }
    expect(server.requests.at(-1)!.token).toBe(player.tokens.accessToken)
  })

  it("refreshes expired tokens once", async () => {
    const signIn = createSignIn()
    server.expiresIn = 30
    const expired = await getTokens(signIn)
    server.expiresIn = 3600

    const save = vi.fn()
    const player = signIn.player(expired, save)
    const samePlayer = signIn.player(expired)
    await Promise.all([...Array(20)].map(() => player.inventory()).concat(samePlayer.inventory()))
    await signIn.player(expired).inventory()

    const refreshes = server.requests.filter(r => r.form.grant_type === "refresh_token")
    expect(refreshes).toHaveLength(1)
    expect(save).toHaveBeenCalledExactlyOnceWith(player.tokens)
    expect(player.tokens.refreshToken).not.toBe(expired.refreshToken)
  })

  it("throws token_invalid once the player is signed out", async () => {
    const signIn = createSignIn()
    const player = signIn.player(await getTokens(signIn))
    await player.signOut()
    await expect(player.inventory()).rejects.toMatchObject({ code: "token_invalid" })

    const expired = signIn.player({ ...player.tokens, expiresAt: 0 })
    await expect(expired.inventory()).rejects.toMatchObject({ status: 401, code: "token_invalid" })
  })
})

describe("token requests", () => {
  it("are retried when rate limited", async () => {
    const signIn = createSignIn()
    const { url, pending } = await signIn.start()
    server.queue.push(json(429, { error: "Rate limit exceeded" }, { "Retry-After": "1" }))
    await signIn.finish(server.approve(url), pending)
    expect(server.requests).toHaveLength(2)
  })

  it("aren't retried after other errors", async () => {
    server.queue.push(error(500, "server_error"))
    await expect(createSignIn().refresh("avr_x")).rejects.toMatchObject({ status: 500 })
    expect(server.requests).toHaveLength(1)
  })

  it("report OAuth errors", async () => {
    const promise = createSignIn({ clientSecret: "wrong" }).refresh("avr_x")
    await expect(promise).rejects.toMatchObject({ status: 401, code: "invalid_client" })
  })
})

it("doesn't log the client secret", () => {
  const output = inspect(createSignIn({ clientSecret: "avs_test" }), {
    depth: 10,
    showHidden: true
  })
  expect(output).not.toContain("avs_test")
})
