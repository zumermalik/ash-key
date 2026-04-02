# ash-key

To build software we need to move fast. One of the greatest expression of rapid prototyping.

But it’s easy to lose everything with a single, careless keystroke. This is a local security tool that forces your environment to protect you from yourself.

ash-key is an aggressive, zero-latency credential wiper: where your environments are scrubbed exactly as fast as you can commit.

Traditional secret scanning happens in the cloud, often alerting you after the code is already pushed, after the bots have already scraped it, creating an inevitable, catastrophic security breach. ash-key bypasses the network entirely, violently locating and redacting complex credentials directly from your local disk and shell history using strict pattern matching.

There are no heavy cloud integrations, no complex API keys to manage, no waiting. How much time do we spend context-switching to rotate compromised keys for a startup, rather than staying in the flow state?

This tool is intended to be used when you are deep in the trenches of an open-source project, iterating on a fast-paced SaaS idea, or configuring environments where accidental credential leakage is a fatal error.

Try it out yourself.

## Architecture

A highly optimized local stack designed for preemptive redaction.
* **The Engine:** Rust (Clap, Regex, Walkdir)
* **The Bouncer:** Bash (Git Pre-commit Hooks)
* **The Target:** Local Environment (Codespaces, bash_history, .env files)

## Development

This is a local CLI tool built for speed. It requires a modern Rust toolchain to compile.

*Ensure you have Cargo installed on your system or within your Codespace.*

### 1. Build the Binary
```bash
cargo build --release