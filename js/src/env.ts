export function env(name: string): string | undefined {
  return globalThis.process?.env?.[name]
}

export function assertServer(secret: string) {
  if ("document" in globalThis) {
    throw new Error(
      `Your ${secret} would be visible to anyone in a browser. Call the API from your server`
    )
  }
}
