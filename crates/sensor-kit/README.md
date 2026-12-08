# Sensor kit

The reusable library from the Rust and AI course. It provides validated sensor
readings, borrowed split iteration, and a training-only mean baseline.

Enable the optional `csv` feature to read records with the header
`split,sensor,temp_c,vibration_mm_s,target`. The core API needs no external
crates. This teaching package is intentionally not published.
