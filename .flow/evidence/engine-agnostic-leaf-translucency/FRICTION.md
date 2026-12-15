15 Dec 2026 — The full GPU gate exposed stale forest fixtures on the requested
base. Initial diagnosis and a separate clean build cost two minutes before
the host confirmed the matching failures on master. The host reserved the
fixture refresh for a separate change. Reuse the base measurements there
and retain the original assertions.
