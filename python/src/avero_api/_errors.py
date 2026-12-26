from __future__ import annotations


class AveroError(Exception):
    """Raised for API errors and failed connections.

    Attributes:
        status: HTTP status, or 0 if there was no response.
        code: Error code, see https://developers.avero.gg/docs/errors
        message: Description of the error.
        resets_at: When the monthly limit resets. Only set for ``month_limit``.
    """

    def __init__(self, status: int, code: str, message: str, resets_at: str | None = None) -> None:
        super().__init__(status, code, message, resets_at)
        self.status = status
        self.code = code
        self.message = message
        self.resets_at = resets_at

    def __str__(self) -> str:
        return self.message
