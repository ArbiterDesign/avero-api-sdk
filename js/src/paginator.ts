export interface Page<T> {
  page: number
  totalPages: number
  items: T[]
}

/** A paginated list. Pages are fetched as you iterate. */
export class Paginator<T> implements AsyncIterable<T> {
  readonly #fetchPage: (page: number) => Promise<Page<T>>

  /** @internal */
  constructor(fetchPage: (page: number) => Promise<Page<T>>) {
    this.#fetchPage = fetchPage
  }

  /** Fetch a single page, starting at 1. */
  page(page = 1): Promise<Page<T>> {
    return this.#fetchPage(page)
  }

  /** Fetch up to `count` items. */
  async take(count: number): Promise<T[]> {
    const items: T[] = []
    if (count <= 0) return items
    for await (const item of this) {
      items.push(item)
      if (items.length >= count) break
    }
    return items
  }

  async *[Symbol.asyncIterator](): AsyncGenerator<T, void, undefined> {
    // New matches push older ones onto the next page, so skip repeats
    let previous = new Set<unknown>()
    for (let page = 1; ; page++) {
      const { items, totalPages } = await this.#fetchPage(page)
      const ids = items.map(item => (item as { id?: string }).id)
      for (const [i, item] of items.entries()) {
        if (ids[i] === undefined || !previous.has(ids[i])) yield item
      }
      if (page >= totalPages) return
      previous = new Set(ids)
    }
  }
}
