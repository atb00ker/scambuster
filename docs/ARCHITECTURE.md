# Scambuster Architecture

## Request flow

Serve the static form and guidance with the Rust API. The browser manages form state and screenshot concealment coordinates. The API validates the input and owns processing and report creation. Keep guidance available even with storage full or submission unavailable. Report source and institution selection are ordinary reference data.

## Evidence boundary

Parse and defang suspected addresses as inert text. Never issue network requests to visitor-provided links. Redact recognized secrets from textual input and strip URL query values. Normalize images, strip metadata and paint over reported regions before storing. Return categories of removed data without returning those values. Input and image bounds protect the process. Logs record route and failure categories without report bodies.

## Retention and access

Store cleaned reports as inert HTML files, one per receipt, under a private report directory. Generate names on the server and keep files at mode 0600 and the directory at mode 0700. There are no site accounts or remote report reads. The operator reads files directly. The server sees plaintext during cleaning and the stored report is readable by someone with disk access. The operator owns disk and backup protection. The service reaps reports older than 90 days hourly and caps total report data at 1 GiB. Separate help content from these storage limits.
