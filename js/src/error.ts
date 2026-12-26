export class AveroError extends Error {
  override readonly name = "AveroError"

  constructor(
    /** HTTP status, or 0 if there was no response. */
    readonly status: number,
    /** Error code, see https://developers.avero.gg/docs/errors */
    readonly code: string,
    message: string,
    /** When the monthly limit resets. Only set for `month_limit`. */
    readonly resetsAt?: string,
    options?: ErrorOptions
  ) {
    super(message, options)
  }
}
