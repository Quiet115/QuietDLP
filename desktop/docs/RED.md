# Network destinations

The UI loads only bundled local resources and invokes Rust commands. Engines connect to the web URLs requested by the user and their associated media/thumbnail hosts. Metadata and update checks use official project distribution endpoints. Never send session data to unrelated domains, include private paths in diagnostics, or load a remote script into the app shell. Local synthetic servers are used in development checks. The final allowlist and bounded thumbnail/update transport require M4/M8 verification.
