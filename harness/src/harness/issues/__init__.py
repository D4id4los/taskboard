"""The issue store: cache, enrichment, ranking, due looks, outbox (design §8).

GitHub stays authoritative (P6): this package is a pull cache plus
private enrichment. It never edits a GitHub-owned field locally, every
cached read carries ``fetched_at``, and every acting verb refreshes its
target rows before it builds its request.
"""
